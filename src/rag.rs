//! Provider-facing retrieval (Fase 3 slice): env config, Rig embedding via
//! the NVIDIA OpenAI-compatible endpoint, the D19-validated vector cache
//! (`index_cache/vectors.json`), exact cosine dense search, and abstain
//! threshold calibration. Chat/agent and the XBRL router land in later
//! phases; this module owns all async provider calls.

use anyhow::{Context, Result};
use rig::embeddings::EmbeddingsBuilder;
use rig::http_client::{Bytes, Exchange, HeaderMap, HttpMiddleware, Result as HttpResult};
use rig::providers::openai::{OpenAI, OpenAIConfig};
use rig::wasm_compat::WasmBoxedFuture;
use rig::AgentBuilder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::ingest::Chunk;

/// Version of the embedded-text prefix format (docs/01). Bump whenever
/// `Chunk::embedded_text()` changes; cached vectors with another version
/// are invalid by signature (D19).
pub const PREFIX_VERSION: u32 = 1;

/// Texts per embedding request (D24): the RPM budget counts requests.
pub const EMBED_BATCH: usize = 32;

/// Minimum spacing between provider requests: 30 RPM operational budget
/// against the provider's hard 40 RPM (D24).
const MIN_REQUEST_INTERVAL: Duration = Duration::from_secs(2);

pub const DEFAULT_BASE_URL: &str = "https://integrate.api.nvidia.com/v1";
pub const DEFAULT_EMBED_MODEL: &str = "nvidia/nemotron-3.5-embed-1b";
pub const DEFAULT_CHAT_MODEL: &str = "z-ai/glm-5.3-flash";

/// Dense-score abstain threshold measured in Fase 3 calibration: weakest
/// positive best-score 0.5039 vs negative Q7 best-score 0.2479, midpoint
/// 0.3759 (recalibrated to 0.37 only in the later D48 pipeline).
pub const ABSTAIN_THRESHOLD: f64 = 0.3759;

/// How many BM25 chunks form the answer context (Fase 4 strategy D28:
/// BM25 context, dense score as abstain gate).
pub const CONTEXT_CHUNKS: usize = 4;

pub struct Config {
    pub api_key: String,
    pub base_url: String,
    pub embed_model: String,
    pub chat_model: String,
}

/// Minimal `.env` reader: `KEY=value` lines, `#` comments ignored. Values
/// already in the environment win. (A tiny reader beats a dependency for
/// the two keys this project uses.)
fn load_dotenv(path: &Path) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let value = value.trim().trim_matches('"').trim_matches('\'');
            if std::env::var_os(key).is_none() {
                // SAFETY of intent: single-threaded startup, before any
                // concurrent env access in this binary.
                std::env::set_var(key, value);
            }
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Config> {
        load_dotenv(Path::new(".env"));
        let api_key = std::env::var("NVIDIA_API_KEY").with_context(|| {
            "NVIDIA_API_KEY not set (environment or .env with mode 600, D43)".to_string()
        })?;
        Ok(Config {
            api_key,
            base_url: std::env::var("NVIDIA_BASE_URL")
                .unwrap_or_else(|_| DEFAULT_BASE_URL.to_string()),
            embed_model: std::env::var("NVIDIA_EMBED_MODEL")
                .unwrap_or_else(|_| DEFAULT_EMBED_MODEL.to_string()),
            chat_model: std::env::var("NVIDIA_CHAT_MODEL")
                .unwrap_or_else(|_| DEFAULT_CHAT_MODEL.to_string()),
        })
    }

    /// OpenAI client whose transport injects `input_type` into embeddings
    /// request bodies (D9: the model is asymmetric and the provider rejects
    /// requests without it; Rig's OpenAI dialect never sends it). Documents
    /// use `"passage"`, queries `"query"` — two differently parameterized
    /// transports, because the two request shapes are indistinguishable at
    /// the transport layer (verified in pinned source by rig-scout).
    fn embedding_client(&self, input_type: &'static str) -> OpenAI {
        let http = rig::rig_reqwest::shared().with_middleware(InjectInputType(input_type));
        OpenAIConfig::new(self.api_key.clone())
            .with_base_url(self.base_url.clone())
            .connect(http)
    }
}

/// Middleware that adds `"input_type"` to embeddings JSON bodies.
struct InjectInputType(&'static str);

/// Insert/replace `input_type` in a JSON object body. Pure and unit-tested.
fn inject_input_type(body: &[u8], input_type: &str) -> HttpResult<Bytes> {
    let permanent = |msg: String| {
        rig::http_client::Error::permanent(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            msg,
        ))
    };
    let mut value: serde_json::Value = serde_json::from_slice(body)
        .map_err(|e| permanent(format!("parsing request body: {e}")))?;
    let obj = value
        .as_object_mut()
        .ok_or_else(|| permanent("request body is not a JSON object".to_string()))?;
    obj.insert(
        "input_type".to_string(),
        serde_json::Value::String(input_type.to_string()),
    );
    let bytes = serde_json::to_vec(&value)
        .map_err(|e| permanent(format!("serializing request body: {e}")))?;
    Ok(Bytes::from(bytes))
}

impl HttpMiddleware for InjectInputType {
    fn before_request_body<'a>(
        &'a self,
        exchange: Exchange<'a>,
        _headers: &'a HeaderMap,
        body: Bytes,
    ) -> WasmBoxedFuture<'a, HttpResult<Bytes>> {
        let input_type = self.0;
        let is_embeddings = exchange.uri.path().ends_with("/embeddings");
        Box::pin(async move {
            if !is_embeddings {
                return Ok(body);
            }
            inject_input_type(&body, input_type)
        })
    }
}

/// Cache signature (D19): vectors are only reusable when model, prefix
/// version, and dimension all match.
pub fn cache_signature(model: &str, dim: usize) -> String {
    format!("{model}|{PREFIX_VERSION}|{dim}")
}

#[derive(Serialize, Deserialize)]
pub struct VectorCache {
    pub model: String,
    pub prefix_version: u32,
    pub dim: usize,
    pub vectors: HashMap<String, Vec<f64>>,
}

impl VectorCache {
    pub fn signature(&self) -> String {
        cache_signature(&self.model, self.dim)
    }

    /// Load and validate against the expected model (D19). A missing,
    /// unparsable, or stale cache yields `None` (caller rebuilds) — never
    /// silently reused. Mixed dimensions are also rejected.
    pub fn load(path: &Path, expected_model: &str) -> Option<VectorCache> {
        let raw = std::fs::read_to_string(path).ok()?;
        let cache: VectorCache = serde_json::from_str(&raw).ok()?;
        if cache.model != expected_model || cache.prefix_version != PREFIX_VERSION {
            eprintln!("warning: vector cache stale (model/prefix mismatch), rebuilding");
            return None;
        }
        if cache.dim == 0 || cache.vectors.values().any(|v| v.len() != cache.dim) {
            eprintln!("warning: vector cache dimension mismatch, rebuilding");
            return None;
        }
        Some(cache)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating {}", parent.display()))?;
        }
        let json = serde_json::to_string(self).context("serializing vector cache")?;
        std::fs::write(path, json).with_context(|| format!("writing {}", path.display()))?;
        // Keep the generated cache inside the D43 permission policy
        // regardless of the process umask.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644))
                .with_context(|| format!("setting permissions on {}", path.display()))?;
        }
        Ok(())
    }
}

pub fn default_cache_path() -> PathBuf {
    PathBuf::from("index_cache/vectors.json")
}

/// D24 rate limiter: at most one provider request per
/// `MIN_REQUEST_INTERVAL`.
struct RateLimiter {
    last: Option<tokio::time::Instant>,
}

impl RateLimiter {
    fn new() -> Self {
        RateLimiter { last: None }
    }

    async fn wait(&mut self) {
        if let Some(last) = self.last {
            let deadline = last + MIN_REQUEST_INTERVAL;
            let now = tokio::time::Instant::now();
            if deadline > now {
                tokio::time::sleep(deadline - now).await;
            }
        }
        self.last = Some(tokio::time::Instant::now());
    }
}

/// Embed texts in batches of `EMBED_BATCH` through the limiter. Order of
/// the returned vectors matches the input (Rig's builder preserves it).
pub async fn embed_texts(config: &Config, texts: &[String]) -> Result<Vec<Vec<f64>>> {
    let model = config
        .embedding_client("passage")
        .embedding(config.embed_model.clone(), None);
    let mut limiter = RateLimiter::new();
    let mut out: Vec<Vec<f64>> = Vec::with_capacity(texts.len());
    for (i, batch) in texts.chunks(EMBED_BATCH).enumerate() {
        limiter.wait().await;
        let docs = EmbeddingsBuilder::new(model.clone())
            .documents(batch.iter().cloned())
            .with_context(|| format!("building embedding documents (batch {i})"))?
            .build()
            .await
            .with_context(|| format!("embedding batch {i} ({} texts)", batch.len()))?;
        if docs.len() != batch.len() {
            anyhow::bail!(
                "embedding batch {i}: expected {} vectors, got {}",
                batch.len(),
                docs.len()
            );
        }
        for (_, embeddings) in docs {
            let first = embeddings
                .into_iter()
                .next()
                .with_context(|| format!("embedding batch {i}: document produced no vector"))?;
            out.push(first.vec);
        }
    }
    Ok(out)
}

/// Embed one query text.
pub async fn embed_query(config: &Config, query: &str) -> Result<Vec<f64>> {
    let model = config
        .embedding_client("query")
        .embedding(config.embed_model.clone(), None);
    let embedding = model
        .embed_text(query)
        .await
        .with_context(|| format!("embedding query: {query}"))?;
    Ok(embedding.vec)
}

/// Cosine similarity; 0.0 for zero or mismatched-length vectors.
pub fn cosine(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let mut dot = 0.0;
    let mut na = 0.0;
    let mut nb = 0.0;
    for (x, y) in a.iter().zip(b) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

/// Exact brute-force dense search over chunks that have a vector.
/// Returns `(chunk_index, cosine)` descending, ties by chunk index.
pub fn dense_search(
    query_vec: &[f64],
    chunks: &[Chunk],
    vectors: &HashMap<String, Vec<f64>>,
) -> Vec<(usize, f64)> {
    let mut hits: Vec<(usize, f64)> = chunks
        .iter()
        .enumerate()
        .filter_map(|(i, c)| vectors.get(&c.chunk_id).map(|v| (i, cosine(query_vec, v))))
        .collect();
    hits.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    hits
}

/// Abstain threshold from calibration scores: midpoint between the weakest
/// positive best-score and the negative question's best score.
pub fn calibrate_threshold(positive_best: &[f64], negative_best: f64) -> f64 {
    let weakest = positive_best.iter().copied().fold(f64::INFINITY, f64::min);
    if weakest.is_finite() {
        (weakest + negative_best) / 2.0
    } else {
        negative_best
    }
}

/// Abstain gate: below the calibrated dense threshold the question is
/// answered with "Tidak ada di dokumen." without calling the chat model.
pub fn should_abstain(best_dense_score: f64) -> bool {
    best_dense_score < ABSTAIN_THRESHOLD
}

/// Figures (numbers with at least 6 digits) quoted in a text, normalized to
/// digit strings (separators removed), deduplicated in order of appearance.
pub fn extract_figures(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tok in text.split_whitespace() {
        let digits: String = tok.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() >= 6 && !out.contains(&digits) {
            out.push(digits);
        }
    }
    out
}

fn dedup_by_page(chunks: Vec<&Chunk>) -> Vec<&Chunk> {
    let mut seen: std::collections::HashSet<(&str, u32)> = std::collections::HashSet::new();
    let mut out = Vec::new();
    for c in chunks {
        if seen.insert((c.file.as_str(), c.page)) {
            out.push(c);
        }
    }
    out
}

/// Deterministic citations (D14, narrowed by D52): when the answer quotes
/// figures, cite only the context chunks containing those figures; fall
/// back to all context chunks — never zero.
pub fn select_citations<'a>(answer: &str, context: &'a [Chunk]) -> Vec<&'a Chunk> {
    let all: Vec<&Chunk> = context.iter().collect();
    let figures = extract_figures(answer);
    if figures.is_empty() {
        return dedup_by_page(all);
    }
    let matched: Vec<&Chunk> = context
        .iter()
        .filter(|c| {
            let chunk_figures = extract_figures(&c.text);
            figures.iter().any(|f| chunk_figures.contains(f))
        })
        .collect();
    if matched.is_empty() {
        dedup_by_page(all)
    } else {
        dedup_by_page(matched)
    }
}

/// True when the model itself abstained (then no `Sumber:` list is printed).
pub fn is_model_abstention(answer: &str) -> bool {
    let lower = answer.to_lowercase();
    lower.contains("tidak ada di dokumen") || lower.contains("tidak ditemukan di dokumen")
}

/// Build the user prompt: numbered context chunks with provenance, then the
/// question and the answer-only-from-context instruction.
pub fn build_answer_prompt(question: &str, context: &[Chunk]) -> String {
    let mut prompt = String::from("Konteks dokumen:\n");
    for (i, c) in context.iter().enumerate() {
        prompt.push_str(&format!(
            "\n[{}] {} hal.{} | {}: {}\n",
            i + 1,
            c.file,
            c.page,
            c.section.as_deref().unwrap_or("-"),
            c.text
        ));
    }
    prompt.push_str(&format!(
        "\nPertanyaan: {question}\nJawab hanya berdasarkan konteks di atas, dalam Bahasa Indonesia yang ringkas. Jika jawaban tidak ada di konteks, katakan tidak tahu. Jangan mengarang angka, alasan, atau sumber."
    ));
    prompt
}

/// System preamble for the answering agent: context-only answers, explicit
/// abstention phrase, no invented figures or sources (D52 anti-speculation).
const ANSWER_PREAMBLE: &str = "Kamu adalah asisten yang menjawab pertanyaan tentang dokumen laporan keuangan hanya berdasarkan konteks yang diberikan dalam pesan pengguna. Jika jawaban tidak ada di konteks, jawab persis: Tidak ada di dokumen. Jangan mengarang angka, alasan perbedaan angka, atau sumber. Jawab ringkas dalam Bahasa Indonesia.";

fn build_agent(config: &Config) -> rig::Agent {
    let client = OpenAIConfig::new(config.api_key.clone())
        .with_base_url(config.base_url.clone())
        .client();
    // .chat() pins the Chat-Completions wire (D10); .completion() would
    // route to /responses, which this endpoint does not support.
    let model = client.chat(config.chat_model.clone());
    AgentBuilder::new(model).preamble(ANSWER_PREAMBLE).build()
}

/// Send one context prompt to the chat agent. Retries up to 3 attempts with
/// linear backoff (2s, 4s) — provider errors are often transient 429/5xx
/// (D52); each attempt re-runs the whole prompt on a fresh runner.
pub async fn answer_with_context(config: &Config, prompt: &str) -> Result<String> {
    let agent = build_agent(config);
    for attempt in 1..=3u64 {
        match agent.prompt(prompt).await {
            Ok(response) => return Ok(response.output()),
            Err(e) => {
                let err = anyhow::Error::from(e).context("chat prompt failed");
                if attempt == 3 {
                    return Err(err);
                }
                tokio::time::sleep(Duration::from_secs(2 * attempt)).await;
            }
        }
    }
    Err(anyhow::anyhow!("chat prompt failed"))
}

/// Ensure every chunk has a vector: load the validated cache, embed only
/// the missing chunks' embedded texts, persist. Returns (cache, newly
/// embedded count).
pub async fn ensure_vectors(
    config: &Config,
    chunks: &[Chunk],
    cache_path: &Path,
) -> Result<(VectorCache, usize)> {
    let mut cache = VectorCache::load(cache_path, &config.embed_model).unwrap_or(VectorCache {
        model: config.embed_model.clone(),
        prefix_version: PREFIX_VERSION,
        dim: 0,
        vectors: HashMap::new(),
    });
    let missing: Vec<&Chunk> = chunks
        .iter()
        .filter(|c| !cache.vectors.contains_key(&c.chunk_id))
        .collect();
    let newly = missing.len();
    if newly > 0 {
        let texts: Vec<String> = missing.iter().map(|c| c.embedded_text()).collect();
        let vectors = embed_texts(config, &texts).await?;
        for (chunk, vec) in missing.iter().zip(vectors) {
            if cache.dim == 0 {
                cache.dim = vec.len();
            } else if vec.len() != cache.dim {
                anyhow::bail!(
                    "provider returned inconsistent dimensions: {} vs {}",
                    vec.len(),
                    cache.dim
                );
            }
            cache.vectors.insert(chunk.chunk_id.clone(), vec);
        }
        if cache.dim == 0 {
            anyhow::bail!("provider returned no vectors");
        }
        cache.save(cache_path)?;
    }
    Ok((cache, newly))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(id: &str, text: &str) -> Chunk {
        Chunk {
            chunk_id: id.to_string(),
            doc_id: "d.pdf".to_string(),
            title: "T".to_string(),
            file: "d.pdf".to_string(),
            page: 1,
            section: None,
            text: text.to_string(),
        }
    }

    #[test]
    fn cosine_properties() {
        assert!((cosine(&[1.0, 0.0], &[1.0, 0.0]) - 1.0).abs() < 1e-9);
        assert!(cosine(&[1.0, 0.0], &[0.0, 1.0]).abs() < 1e-9);
        assert!((cosine(&[1.0, 0.0], &[-1.0, 0.0]) + 1.0).abs() < 1e-9);
        assert_eq!(cosine(&[1.0], &[1.0, 2.0]), 0.0);
        assert_eq!(cosine(&[0.0, 0.0], &[1.0, 0.0]), 0.0);
    }

    #[test]
    fn dense_search_ranks_and_skips_missing_vectors() {
        let chunks = vec![chunk("a", "x"), chunk("b", "y"), chunk("c", "z")];
        let mut vectors = HashMap::new();
        vectors.insert("a".to_string(), vec![0.0, 1.0]);
        vectors.insert("b".to_string(), vec![1.0, 0.0]);
        // "c" has no vector and must not appear.
        let hits = dense_search(&[1.0, 0.1], &chunks, &vectors);
        assert_eq!(hits.first().map(|h| h.0), Some(1));
        assert!(hits.iter().all(|h| h.0 != 2));
    }

    #[test]
    fn calibration_is_midpoint_of_weakest_positive_and_negative() {
        let t = calibrate_threshold(&[0.9, 0.6, 0.8], 0.2);
        assert!((t - 0.4).abs() < 1e-9);
    }

    #[test]
    fn cache_signature_and_validation() {
        assert_eq!(
            cache_signature("m", 2048),
            format!("m|{PREFIX_VERSION}|2048")
        );
        let dir = std::env::temp_dir().join(format!("idx-rag-cache-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("vectors.json");
        let mut vectors = HashMap::new();
        vectors.insert("a".to_string(), vec![1.0, 2.0]);
        let good = VectorCache {
            model: "m".to_string(),
            prefix_version: PREFIX_VERSION,
            dim: 2,
            vectors,
        };
        good.save(&path).expect("save");
        assert!(VectorCache::load(&path, "m").is_some());
        assert!(
            VectorCache::load(&path, "other-model").is_none(),
            "model mismatch must invalidate"
        );
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn inject_input_type_rewrites_json_object() {
        let out = inject_input_type(br#"{"model":"m","input":["a","b"]}"#, "passage")
            .expect("injection succeeds");
        let value: serde_json::Value = serde_json::from_slice(&out).expect("valid JSON");
        assert_eq!(value["input_type"], "passage");
        assert_eq!(value["model"], "m");
        assert_eq!(value["input"][1], "b");
        assert!(inject_input_type(b"not json", "query").is_err());
        assert!(inject_input_type(b"[1,2]", "query").is_err());
    }

    #[test]
    fn embedding_clients_construct_offline() {
        // Construction only (no send): both parameterized clients build and
        // expose an embedding model.
        let config = Config {
            api_key: "key".to_string(),
            base_url: DEFAULT_BASE_URL.to_string(),
            embed_model: DEFAULT_EMBED_MODEL.to_string(),
            chat_model: DEFAULT_CHAT_MODEL.to_string(),
        };
        let _passage = config.embedding_client("passage");
        let _query = config.embedding_client("query");
    }

    #[test]
    fn abstain_gate_uses_calibrated_threshold() {
        assert!(should_abstain(0.2479), "Q7-like score abstains");
        assert!(!should_abstain(0.5039), "weakest positive passes");
        assert!(!should_abstain(ABSTAIN_THRESHOLD));
    }

    #[test]
    fn figures_extraction_rules() {
        assert_eq!(
            extract_figures("Totalnya 1.533.763.445 pada 2025, lalu 1.533.763.445 lagi dan 99"),
            vec!["1533763445".to_string()]
        );
        assert!(extract_figures("tidak ada angka besar").is_empty());
    }

    #[test]
    fn citations_narrow_to_figure_chunks_with_fallback() {
        let mut c1 = chunk("1", "total aset lain 9.876.543");
        c1.file = "a.pdf".to_string();
        c1.page = 1;
        let mut c2 = chunk("2", "total aset 1.533.763.445");
        c2.file = "b.pdf".to_string();
        c2.page = 7;
        let mut c3 = chunk("3", "teks lain tanpa figur");
        c3.file = "c.pdf".to_string();
        c3.page = 2;
        let context = vec![c1, c2, c3];

        let narrowed = select_citations("Jawabannya 1.533.763.445 juta.", &context);
        assert_eq!(narrowed.len(), 1);
        assert_eq!(narrowed[0].file, "b.pdf");

        let fallback = select_citations("Jawabannya 555.555.555.", &context);
        assert_eq!(
            fallback.len(),
            3,
            "figure nowhere: fall back to all, never zero"
        );

        let no_fig = select_citations("Dokumen itu memuat laporan tersebut.", &context);
        assert_eq!(no_fig.len(), 3);
    }

    #[test]
    fn model_abstention_detection() {
        assert!(is_model_abstention("Maaf, tidak ada di dokumen."));
        assert!(!is_model_abstention("Total aset adalah 1.533.763.445."));
    }

    #[test]
    fn answer_prompt_carries_provenance_and_question() {
        let mut c = chunk("1", "isi konteks");
        c.file = "a.pdf".to_string();
        c.page = 3;
        let prompt = build_answer_prompt("Berapa total aset?", &[c]);
        assert!(prompt.contains("a.pdf hal.3"));
        assert!(prompt.contains("Pertanyaan: Berapa total aset?"));
        assert!(prompt.contains("isi konteks"));
    }

    #[test]
    fn agent_constructs_offline() {
        // Construction only (no send): chat model handle + builder + preamble.
        let config = Config {
            api_key: "key".to_string(),
            base_url: DEFAULT_BASE_URL.to_string(),
            embed_model: DEFAULT_EMBED_MODEL.to_string(),
            chat_model: DEFAULT_CHAT_MODEL.to_string(),
        };
        let _agent = build_agent(&config);
    }

    /// Live chat check: one prompt, needs NVIDIA_API_KEY, spends chat RPM.
    #[tokio::test]
    #[ignore = "live NVIDIA chat call; needs NVIDIA_API_KEY"]
    async fn live_answer_with_context() {
        let config = Config::from_env().expect("config");
        let prompt = build_answer_prompt(
            "Angka berapa yang tertulis di konteks?",
            &[chunk("1", "Angkanya adalah 42.")],
        );
        let answer = answer_with_context(&config, &prompt)
            .await
            .expect("live answer");
        assert!(!answer.trim().is_empty());
    }

    /// Live provider check (D9: nemotron-3.5-embed-1b is 2048d). Ignored by
    /// default: needs NVIDIA_API_KEY and spends RPM budget (docs/03).
    #[tokio::test]
    #[ignore = "live NVIDIA call; needs NVIDIA_API_KEY"]
    async fn live_embedding_dimension() {
        let config = Config::from_env().expect("config");
        let vecs = embed_texts(&config, &["uji embedding".to_string()])
            .await
            .expect("embed");
        assert_eq!(vecs.len(), 1);
        assert_eq!(vecs[0].len(), 2048);
    }
}
