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
/// v2 (Fase 7): title in the prefix is now the company name (`PT … Tbk`).
/// v3 (D42): title truncated to the `PT … Tbk` span.
pub const PREFIX_VERSION: u32 = 3;

/// Texts per embedding request (D24): the RPM budget counts requests.
pub const EMBED_BATCH: usize = 32;

/// Minimum spacing between provider requests: 30 RPM operational budget
/// against the provider's hard 40 RPM (D24).
const MIN_REQUEST_INTERVAL: Duration = Duration::from_secs(2);

pub const DEFAULT_BASE_URL: &str = "https://integrate.api.nvidia.com/v1";
pub const DEFAULT_EMBED_MODEL: &str = "nvidia/nemotron-3.5-embed-1b";
pub const DEFAULT_CHAT_MODEL: &str = "z-ai/glm-5.3-flash";

/// Dense-score abstain threshold, recalibrated per pipeline change:
/// Fase 3 (prefix v1): (0.5039, 0.2479) → 0.3759; Fase 7 (prefix v2):
/// (0.5878, 0.2457) → 0.4167; Fase 8 (mixed extraction): weakest positive
/// 0.5384 vs Q7 0.2457 → midpoint 0.3921. (The later D48 value 0.37 belongs
/// to the two-stage pipeline, a different distribution.)
pub const ABSTAIN_THRESHOLD: f64 = 0.3921;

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

/// Legacy JSON vector cache (pre-D41, Fase 3 era). Import-only: when the
/// SQLite store is first created, a still-valid legacy file is migrated
/// into it and renamed aside — vectors are never re-embedded for the
/// migration itself.
#[derive(Serialize, Deserialize)]
pub struct VectorCache {
    pub model: String,
    pub prefix_version: u32,
    pub dim: usize,
    pub vectors: HashMap<String, Vec<f64>>,
}

impl VectorCache {
    /// Load and validate a legacy cache against the expected model (D19).
    /// Missing, unparsable, or stale files yield `None`.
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
}

pub fn default_cache_path() -> PathBuf {
    PathBuf::from("index_cache/vectors.json")
}

/// Write JSON (creating parent dirs), then normalize permissions to 0644
/// under the D43 policy regardless of umask (Unix).
fn save_json<T: Serialize>(path: &Path, value: &T, what: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating {}", parent.display()))?;
    }
    let json = serde_json::to_string(value).with_context(|| format!("serializing {what}"))?;
    std::fs::write(path, json).with_context(|| format!("writing {} ({what})", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644))
            .with_context(|| format!("setting permissions on {}", path.display()))?;
    }
    Ok(())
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
/// Each batch retries up to 3 times with linear backoff (2s/4s) through
/// the limiter — transient provider 429/502s must not lose a 12-minute
/// corpus embedding (observed live in D42 re-embed).
pub async fn embed_texts(config: &Config, texts: &[String]) -> Result<Vec<Vec<f64>>> {
    let model = config
        .embedding_client("passage")
        .embedding(config.embed_model.clone(), None);
    let mut limiter = RateLimiter::new();
    let mut out: Vec<Vec<f64>> = Vec::with_capacity(texts.len());
    for (i, batch) in texts.chunks(EMBED_BATCH).enumerate() {
        let mut docs = None;
        let mut last_err: Option<anyhow::Error> = None;
        for attempt in 1..=3u64 {
            limiter.wait().await;
            let built = EmbeddingsBuilder::new(model.clone())
                .documents(batch.iter().cloned())
                .with_context(|| format!("building embedding documents (batch {i})"))?
                .build()
                .await;
            match built {
                Ok(d) => {
                    docs = Some(d);
                    break;
                }
                Err(e) => {
                    last_err = Some(
                        anyhow::Error::from(e)
                            .context(format!("embedding batch {i} ({} texts)", batch.len())),
                    );
                    if attempt < 3 {
                        tokio::time::sleep(Duration::from_secs(2 * attempt)).await;
                    }
                }
            }
        }
        let docs = match (docs, last_err) {
            (Some(d), _) => d,
            (None, Some(e)) => return Err(e),
            (None, None) => anyhow::bail!("embedding batch {i} failed without error"),
        };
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

/// Reject blank questions locally, before any provider call (QA fix: ""
/// previously failed as a provider 400 deep inside `embed_query`).
pub fn validate_question(question: &str) -> Result<()> {
    anyhow::ensure!(!question.trim().is_empty(), "question must not be blank");
    Ok(())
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

/// Ensure every chunk has a vector in the SQLite store (D41): validate the
/// stored signature (model/prefix) on open, migrate a still-valid legacy
/// JSON cache on first creation, prune superseded ids (the manifest is
/// the source of truth), then embed only the missing chunks. Returns
/// (store, newly embedded count); migrated vectors do not count as newly.
pub async fn ensure_vectors(
    config: &Config,
    chunks: &[Chunk],
    db_path: &Path,
) -> Result<(crate::store::VectorStore, usize)> {
    use crate::store::{VectorInfo, VectorStore};
    let store = VectorStore::open(db_path)?;
    let existing = store.info()?;
    let valid = matches!(
        &existing,
        Some(info)
            if info.model == config.embed_model && info.prefix_version == PREFIX_VERSION
    );
    if !valid && existing.is_some() {
        eprintln!("warning: vector store stale (model/prefix mismatch), rebuilding");
    }
    let mut needs_init = !valid;
    if needs_init {
        if let Some(legacy) = VectorCache::load(&default_cache_path(), &config.embed_model) {
            store.reset(&VectorInfo {
                model: config.embed_model.clone(),
                prefix_version: PREFIX_VERSION,
                dim: legacy.dim,
            })?;
            for (id, vec) in &legacy.vectors {
                store.upsert(id, vec)?;
            }
            let migrated_path = default_cache_path().with_extension("json.migrated");
            let _ = std::fs::rename(default_cache_path(), &migrated_path);
            eprintln!(
                "migrated {} vectors from legacy JSON cache into SQLite store",
                legacy.vectors.len()
            );
            needs_init = false;
        }
    }
    if needs_init {
        // Stale signature without a migratable legacy cache: drop the old
        // schema NOW (reusing its dim for the vec0 table), otherwise its
        // vectors would be mistaken for current ones below.
        if let Some(old) = &existing {
            store.reset(&VectorInfo {
                model: config.embed_model.clone(),
                prefix_version: PREFIX_VERSION,
                dim: old.dim,
            })?;
            needs_init = false;
        }
    }
    let current_ids: std::collections::HashSet<&str> =
        chunks.iter().map(|c| c.chunk_id.as_str()).collect();
    store.prune_except(&current_ids)?;
    let have = store.ids()?;
    let missing: Vec<&Chunk> = chunks
        .iter()
        .filter(|c| !have.contains(&c.chunk_id))
        .collect();
    let newly = missing.len();
    if newly > 0 {
        let texts: Vec<String> = missing.iter().map(|c| c.embedded_text()).collect();
        let vectors = embed_texts(config, &texts).await?;
        let dim = vectors
            .first()
            .map(|v| v.len())
            .context("provider returned no vectors")?;
        if needs_init {
            store.reset(&VectorInfo {
                model: config.embed_model.clone(),
                prefix_version: PREFIX_VERSION,
                dim,
            })?;
        }
        for (chunk, vec) in missing.iter().zip(vectors) {
            if vec.len() != dim {
                anyhow::bail!(
                    "provider returned inconsistent dimensions: {} vs {dim}",
                    vec.len()
                );
            }
            store.upsert(&chunk.chunk_id, &vec)?;
        }
    }
    Ok((store, newly))
}

// ---- Fase 6 corpus manifest sync (D31) + read-only ask load (D40) ----

#[derive(Serialize, Deserialize, Clone)]
pub struct ManifestEntry {
    /// Path relative to the corpus root, `/`-joined.
    pub doc_id: String,
    pub title: String,
    /// FNV-1a hex of the file bytes at sync time.
    pub file_hash: String,
    pub chunker_version: u32,
    /// `Some(msg)` marks an isolated failure (corrupt/no-text PDF): the
    /// document contributes no chunks but does not fail the corpus.
    pub error: Option<String>,
    pub chunks: Vec<Chunk>,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Manifest {
    pub entries: Vec<ManifestEntry>,
}

#[derive(Default, Debug)]
pub struct SyncReport {
    pub added: usize,
    pub changed: usize,
    pub reused: usize,
    pub removed: usize,
    pub failed: Vec<String>,
    pub total_chunks: usize,
}

pub fn default_manifest_path() -> PathBuf {
    PathBuf::from("index_cache/chunks.json")
}

impl Manifest {
    fn load_or_empty(path: &Path) -> Result<Manifest> {
        if !path.exists() {
            return Ok(Manifest::default());
        }
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("reading manifest {}", path.display()))?;
        serde_json::from_str(&raw).with_context(|| format!("parsing manifest {}", path.display()))
    }

    fn save(&self, path: &Path) -> Result<()> {
        save_json(path, self, "manifest")
    }
}

/// Recursively collect files whose name ends with `suffix`, sorted.
fn collect_by_suffix(dir: &Path, suffix: &str) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let entries =
            std::fs::read_dir(&d).with_context(|| format!("reading corpus dir {}", d.display()))?;
        for entry in entries {
            let entry = entry.with_context(|| format!("reading entry in {}", d.display()))?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase().ends_with(suffix))
                .unwrap_or(false)
            {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

fn collect_pdfs(dir: &Path) -> Result<Vec<PathBuf>> {
    collect_by_suffix(dir, ".pdf")
}

fn doc_id_for(dir: &Path, path: &Path) -> String {
    path.strip_prefix(dir)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Sync the manifest with the corpus directory: new/changed PDFs are
/// re-extracted and re-chunked, unchanged ones (hash + chunker version
/// match) reuse stored chunks, deleted ones are dropped, and corrupt
/// PDFs are isolated as `Failed` entries (D31). Saves the manifest.
pub fn sync_corpus(dir: &Path, manifest_path: &Path) -> Result<(Manifest, SyncReport)> {
    let mut old: HashMap<String, ManifestEntry> = Manifest::load_or_empty(manifest_path)?
        .entries
        .into_iter()
        .map(|e| (e.doc_id.clone(), e))
        .collect();
    let mut report = SyncReport::default();
    let mut new_entries: Vec<ManifestEntry> = Vec::new();

    for path in collect_pdfs(dir)? {
        let doc_id = doc_id_for(dir, &path);
        let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let hash = crate::ingest::hash_hex(&bytes);
        let reusable = match old.remove(&doc_id) {
            Some(entry)
                if entry.error.is_none()
                    && entry.file_hash == hash
                    && entry.chunker_version == crate::ingest::CHUNKER_VERSION =>
            {
                report.reused += 1;
                Some(entry)
            }
            prev => {
                if prev.is_some() {
                    report.changed += 1;
                } else {
                    report.added += 1;
                }
                None
            }
        };
        if let Some(entry) = reusable {
            new_entries.push(entry);
            continue;
        }
        let file = file_name_of(&path);
        let processed = crate::ingest::extract_pages_for_chunking(&path).map(|pages| {
            let title = crate::ingest::extract_title(&pages, &file);
            let chunks = crate::ingest::chunk_document(&doc_id, &title, &file, &pages);
            (title, chunks)
        });
        match processed {
            Ok((title, chunks)) => new_entries.push(ManifestEntry {
                doc_id,
                title,
                file_hash: hash,
                chunker_version: crate::ingest::CHUNKER_VERSION,
                error: None,
                chunks,
            }),
            Err(e) => {
                report.failed.push(doc_id.clone());
                new_entries.push(ManifestEntry {
                    doc_id,
                    title: file,
                    file_hash: hash,
                    chunker_version: crate::ingest::CHUNKER_VERSION,
                    error: Some(format!("{e:#}")),
                    chunks: Vec::new(),
                });
            }
        }
    }
    report.removed = old.len();
    new_entries.sort_by(|a, b| a.doc_id.cmp(&b.doc_id));
    report.total_chunks = new_entries.iter().map(|e| e.chunks.len()).sum();
    let manifest = Manifest {
        entries: new_entries,
    };
    manifest.save(manifest_path)?;
    Ok((manifest, report))
}

/// Read-only corpus load for `ask` (D40): chunks come from the manifest
/// built by `ingest`; the directory and manifest must agree (indexed set
/// equals on-disk PDFs, hashes match), otherwise the command fails closed
/// with a "run ingest first" message and never syncs.
pub fn load_corpus_chunks(dir: &Path, manifest_path: &Path) -> Result<Vec<Chunk>> {
    if !manifest_path.exists() {
        anyhow::bail!(
            "manifest not found at {} — run ingest first",
            manifest_path.display()
        );
    }
    let manifest = Manifest::load_or_empty(manifest_path)?;
    let by_id: HashMap<&str, &ManifestEntry> = manifest
        .entries
        .iter()
        .map(|e| (e.doc_id.as_str(), e))
        .collect();
    let pdfs = collect_pdfs(dir)?;
    let mut on_disk: std::collections::HashSet<String> = std::collections::HashSet::new();
    for path in &pdfs {
        let doc_id = doc_id_for(dir, path);
        on_disk.insert(doc_id.clone());
        match by_id.get(doc_id.as_str()) {
            None => anyhow::bail!("{doc_id} is not indexed — run ingest first"),
            Some(entry) if entry.error.is_none() => {
                let bytes =
                    std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
                if crate::ingest::hash_hex(&bytes) != entry.file_hash {
                    anyhow::bail!("{doc_id} changed since last ingest — run ingest first");
                }
            }
            Some(_) => {} // isolated Failed entry: contributes no chunks
        }
    }
    for entry in manifest.entries.iter().filter(|e| e.error.is_none()) {
        if !on_disk.contains(&entry.doc_id) {
            anyhow::bail!(
                "indexed document {} is missing from {} — run ingest first",
                entry.doc_id,
                dir.display()
            );
        }
    }
    Ok(manifest
        .entries
        .into_iter()
        .flat_map(|e| e.chunks)
        .collect())
}

// ---- Fase 9 XBRL numeric path (D37): cache sync + deterministic router ----

#[derive(Serialize, Deserialize, Clone)]
pub struct XbrlCacheEntry {
    pub doc_id: String,
    pub file_hash: String,
    pub error: Option<String>,
    pub document: Option<crate::ingest::XbrlDocument>,
}

#[derive(Serialize, Deserialize, Default)]
pub struct XbrlCache {
    pub entries: Vec<XbrlCacheEntry>,
}

#[derive(Default, Debug)]
pub struct XbrlSyncReport {
    pub added: usize,
    pub changed: usize,
    pub reused: usize,
    pub removed: usize,
    pub failed: Vec<String>,
    pub documents: usize,
    pub facts: usize,
}

pub fn default_xbrl_path() -> PathBuf {
    PathBuf::from("index_cache/xbrl.json")
}

fn collect_xbrl_zips(dir: &Path) -> Result<Vec<PathBuf>> {
    collect_by_suffix(dir, "_instance.zip")
}

/// Sync the XBRL cache with `*_Instance.zip` files in the corpus, using
/// the same hash pattern as the chunk manifest (D31/D37): unchanged
/// archives reuse parsed documents, corrupt ones are isolated.
pub fn sync_xbrl(
    dir: &Path,
    cache_path: &Path,
) -> Result<(Vec<crate::ingest::XbrlDocument>, XbrlSyncReport)> {
    let old_entries: Vec<XbrlCacheEntry> = if cache_path.exists() {
        let raw = std::fs::read_to_string(cache_path)
            .with_context(|| format!("reading {}", cache_path.display()))?;
        let cache: XbrlCache = serde_json::from_str(&raw)
            .with_context(|| format!("parsing {}", cache_path.display()))?;
        cache.entries
    } else {
        Vec::new()
    };
    let mut old: HashMap<String, XbrlCacheEntry> = old_entries
        .into_iter()
        .map(|e| (e.doc_id.clone(), e))
        .collect();
    let mut report = XbrlSyncReport::default();
    let mut new_entries: Vec<XbrlCacheEntry> = Vec::new();

    for path in collect_xbrl_zips(dir)? {
        let doc_id = doc_id_for(dir, &path);
        let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let hash = crate::ingest::hash_hex(&bytes);
        let reusable = match old.remove(&doc_id) {
            Some(entry)
                if entry.error.is_none() && entry.file_hash == hash && entry.document.is_some() =>
            {
                report.reused += 1;
                Some(entry)
            }
            prev => {
                if prev.is_some() {
                    report.changed += 1;
                } else {
                    report.added += 1;
                }
                None
            }
        };
        if let Some(entry) = reusable {
            new_entries.push(entry);
            continue;
        }
        match crate::ingest::read_xbrl_zip(&path, &doc_id) {
            Ok(document) => new_entries.push(XbrlCacheEntry {
                doc_id,
                file_hash: hash,
                error: None,
                document: Some(document),
            }),
            Err(e) => {
                report.failed.push(doc_id.clone());
                new_entries.push(XbrlCacheEntry {
                    doc_id,
                    file_hash: hash,
                    error: Some(format!("{e:#}")),
                    document: None,
                });
            }
        }
    }
    report.removed = old.len();
    new_entries.sort_by(|a, b| a.doc_id.cmp(&b.doc_id));
    let documents: Vec<crate::ingest::XbrlDocument> = new_entries
        .iter()
        .filter_map(|e| e.document.clone())
        .collect();
    report.documents = documents.len();
    report.facts = documents.iter().map(|d| d.facts.len()).sum();
    XbrlCache {
        entries: new_entries,
    }
    .save(cache_path)?;
    Ok((documents, report))
}

impl XbrlCache {
    fn save(&self, path: &Path) -> Result<()> {
        save_json(path, self, "XBRL cache")
    }
}

/// Read-only XBRL load for `ask`: every archive must be indexed and its
/// content hash must still match the cache (fail-closed, run ingest first).
pub fn load_xbrl_documents(
    dir: &Path,
    cache_path: &Path,
) -> Result<Vec<crate::ingest::XbrlDocument>> {
    if !cache_path.exists() {
        anyhow::bail!(
            "XBRL cache not found at {} — run ingest first",
            cache_path.display()
        );
    }
    let raw = std::fs::read_to_string(cache_path)
        .with_context(|| format!("reading {}", cache_path.display()))?;
    let cache: XbrlCache =
        serde_json::from_str(&raw).with_context(|| format!("parsing {}", cache_path.display()))?;
    let by_id: HashMap<&str, &XbrlCacheEntry> = cache
        .entries
        .iter()
        .map(|e| (e.doc_id.as_str(), e))
        .collect();
    let mut on_disk: std::collections::HashSet<String> = std::collections::HashSet::new();
    for path in collect_xbrl_zips(dir)? {
        let doc_id = doc_id_for(dir, &path);
        on_disk.insert(doc_id.clone());
        match by_id.get(doc_id.as_str()) {
            None => anyhow::bail!("{doc_id} is not indexed — run ingest first"),
            Some(entry) if entry.error.is_none() => {
                let bytes =
                    std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
                if crate::ingest::hash_hex(&bytes) != entry.file_hash {
                    anyhow::bail!("{doc_id} changed since last ingest — run ingest first");
                }
            }
            Some(_) => {}
        }
    }
    for entry in cache.entries.iter().filter(|e| e.error.is_none()) {
        if !on_disk.contains(&entry.doc_id) {
            anyhow::bail!(
                "indexed XBRL document {} is missing from {} — run ingest first",
                entry.doc_id,
                dir.display()
            );
        }
    }
    Ok(cache
        .entries
        .into_iter()
        .filter_map(|e| e.document)
        .collect())
}

/// Period requested by a question: a point in time or a quarter duration.
#[derive(Debug, PartialEq)]
pub enum PeriodQuery {
    Instant(String),
    Duration(String, String),
}

fn month_number(tok: &str) -> Option<u32> {
    Some(match tok {
        "januari" | "jan" | "january" => 1,
        "februari" | "feb" | "february" => 2,
        "maret" | "mar" | "march" => 3,
        "april" | "apr" => 4,
        "mei" | "may" => 5,
        "juni" | "jun" | "june" => 6,
        "juli" | "jul" | "july" => 7,
        "agustus" | "aug" | "august" => 8,
        "september" | "sep" | "sept" => 9,
        "oktober" | "oct" | "october" => 10,
        "november" | "nov" => 11,
        "desember" | "dec" | "december" => 12,
        _ => return None,
    })
}

const MONTH_NAMES_ID: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

fn question_tokens(question: &str) -> Vec<String> {
    question
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Parse "per 31 Maret 2025" (instant) or "triwulan I 2025" (duration).
pub fn parse_period_query(question: &str) -> Option<PeriodQuery> {
    let toks = question_tokens(question);
    for w in toks.windows(3) {
        if let (Ok(day), Some(month), Ok(year)) = (
            w[0].parse::<u32>(),
            month_number(&w[1]),
            w[2].parse::<u32>(),
        ) {
            if (1..=31).contains(&day) && (1000..=9999).contains(&year) {
                return Some(PeriodQuery::Instant(format!(
                    "{year:04}-{month:02}-{day:02}"
                )));
            }
        }
    }
    for (i, t) in toks.iter().enumerate() {
        if t == "triwulan" || t == "kuartal" {
            let qnum = toks.get(i + 1).and_then(|t| match t.as_str() {
                "i" => Some(1),
                "ii" => Some(2),
                "iii" => Some(3),
                "iv" => Some(4),
                _ => t.parse::<u32>().ok().filter(|n| (1..=4).contains(n)),
            })?;
            let year = toks
                .iter()
                .skip(i + 1)
                .take(3)
                .find_map(|t| t.parse::<u32>().ok().filter(|y| (1000..=9999).contains(y)))?;
            let start_month = (qnum - 1) * 3 + 1;
            let end_month = qnum * 3;
            let end_day = if end_month == 3 || end_month == 12 {
                31
            } else {
                30
            };
            return Some(PeriodQuery::Duration(
                format!("{year:04}-{start_month:02}-01"),
                format!("{year:04}-{end_month:02}-{end_day:02}"),
            ));
        }
    }
    None
}

/// Map a question phrase to (XBRL concept, Indonesian label). Order matters:
/// specific "aset tidak lancar" before "aset lancar" before "total aset"
/// (and likewise "non-current assets" before "current assets", since the
/// former contains the latter as a substring). English aliases (QA fix:
/// holdout H15/H8 wording) map to the same concepts; labels stay Indonesian.
pub fn detect_concept(question: &str) -> Option<(&'static str, &'static str)> {
    let q = question.to_lowercase();
    const MAP: [(&str, &str, &str); 15] = [
        ("aset tidak lancar", "NonCurrentAssets", "Aset tidak lancar"),
        (
            "non-current assets",
            "NonCurrentAssets",
            "Aset tidak lancar",
        ),
        ("noncurrent assets", "NonCurrentAssets", "Aset tidak lancar"),
        ("aset lancar", "CurrentAssets", "Aset lancar"),
        ("current assets", "CurrentAssets", "Aset lancar"),
        ("laba bersih", "ProfitLoss", "Laba bersih"),
        ("net profit", "ProfitLoss", "Laba bersih"),
        ("net income", "ProfitLoss", "Laba bersih"),
        ("pendapatan bunga", "InterestIncome", "Pendapatan bunga"),
        ("interest income", "InterestIncome", "Pendapatan bunga"),
        ("total aset", "Assets", "Total aset"),
        ("jumlah aset", "Assets", "Total aset"),
        ("aset total", "Assets", "Total aset"),
        ("total aktiva", "Assets", "Total aset"),
        ("total assets", "Assets", "Total aset"),
    ];
    MAP.iter()
        .find(|(phrase, _, _)| q.contains(phrase))
        .map(|(_, concept, label)| (*concept, *label))
}

fn normalized_name_tokens(name: &str) -> Vec<String> {
    const STOP: [&str; 8] = [
        "pt",
        "tbk",
        "persero",
        "perseroan",
        "perusahaan",
        "dan",
        "entitas",
        "anaknya",
    ];
    question_tokens(name)
        .into_iter()
        .map(|t| {
            if t == "telekomunikasi" {
                "telkom".to_string()
            } else {
                t
            }
        })
        .filter(|t| !STOP.contains(&t.as_str()))
        .collect()
}

fn entity_matches(entity_name: &str, question: &str) -> bool {
    let core = normalized_name_tokens(entity_name);
    if core.is_empty() {
        return false;
    }
    let q_tokens: std::collections::HashSet<String> =
        normalized_name_tokens(question).into_iter().collect();
    core.iter().all(|t| q_tokens.contains(t))
}

fn period_matches(fact_period: &crate::ingest::XbrlPeriod, query: &PeriodQuery) -> bool {
    match query {
        PeriodQuery::Instant(date) => fact_period.start.is_none() && fact_period.end == *date,
        PeriodQuery::Duration(start, end) => {
            fact_period.start.as_deref() == Some(start.as_str()) && fact_period.end == *end
        }
    }
}

fn group_thousands(raw: &str) -> String {
    let (sign, digits) = match raw.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", raw),
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return raw.to_string();
    }
    let mut out = String::new();
    for (i, b) in digits.bytes().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(b as char);
    }
    format!("{sign}{out}")
}

fn period_label(query: &PeriodQuery) -> String {
    match query {
        PeriodQuery::Instant(date) => {
            let mut parts = date.split('-');
            let year = parts.next().unwrap_or("");
            let month: u32 = parts.next().and_then(|m| m.parse().ok()).unwrap_or(1);
            let day: u32 = parts.next().and_then(|d| d.parse().ok()).unwrap_or(1);
            format!(
                "{day} {} {year}",
                MONTH_NAMES_ID[(month.clamp(1, 12) - 1) as usize]
            )
        }
        PeriodQuery::Duration(_, end) => {
            let mut parts = end.split('-');
            let year = parts.next().unwrap_or("");
            let month: u32 = parts.next().and_then(|m| m.parse().ok()).unwrap_or(1);
            let quarter = ["I", "II", "III", "IV"][((month.max(1) - 1) / 3) as usize];
            format!("triwulan {quarter} {year}")
        }
    }
}

/// Deterministic numeric router (D37): answers only when company, concept,
/// and period resolve to exactly one distinct dimensionless fact; otherwise
/// returns `None` and the caller falls through to the RAG path.
pub fn route_xbrl(question: &str, docs: &[crate::ingest::XbrlDocument]) -> Option<String> {
    let (concept, label) = detect_concept(question)?;
    let period_query = parse_period_query(question)?;
    let mut distinct_values: Vec<String> = Vec::new();
    let mut chosen: Option<(&crate::ingest::XbrlDocument, &crate::ingest::XbrlFact)> = None;
    for doc in docs
        .iter()
        .filter(|d| entity_matches(&d.entity_name, question))
    {
        for fact in doc
            .facts
            .iter()
            .filter(|f| f.concept == concept && !f.period.dimensioned)
            .filter(|f| period_matches(&f.period, &period_query))
        {
            if !distinct_values.contains(&fact.value) {
                distinct_values.push(fact.value.clone());
            }
            if chosen.is_none() {
                chosen = Some((doc, fact));
            }
        }
    }
    if distinct_values.len() != 1 {
        return None;
    }
    let (doc, fact) = chosen?;
    let when = match &period_query {
        PeriodQuery::Instant(_) => "per",
        PeriodQuery::Duration(_, _) => "pada",
    };
    Some(format!(
        "{label} {} {when} {} adalah {} {} (konsep {}, instance XBRL {}, periode {} s.d. {}, satuan {}).",
        doc.entity_name,
        period_label(&period_query),
        group_thousands(&fact.value),
        fact.unit_ref,
        fact.concept,
        doc.doc_id,
        fact.period.start.as_deref().unwrap_or(&fact.period.end),
        fact.period.end,
        fact.unit_ref
    ))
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
    fn calibration_is_midpoint_of_weakest_positive_and_negative() {
        let t = calibrate_threshold(&[0.9, 0.6, 0.8], 0.2);
        assert!((t - 0.4).abs() < 1e-9);
    }

    #[test]
    fn legacy_cache_validation() {
        let dir = std::env::temp_dir().join(format!("ragnamok-cache-test-{}", std::process::id()));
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
        std::fs::write(&path, serde_json::to_string(&good).expect("serialize"))
            .expect("write legacy");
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
        // Fase 8 recalibration (mixed extraction): Q7 0.2457 vs weakest positive 0.5384.
        assert!(should_abstain(0.2457), "Q7-like score abstains");
        assert!(!should_abstain(0.5384), "weakest positive passes");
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
    fn blank_question_rejected_locally() {
        // Regression (QA): "" reached the provider and failed with its 400.
        assert!(validate_question("").is_err());
        assert!(validate_question("   ").is_err());
        assert!(validate_question("Berapa total aset?").is_ok());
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

    #[test]
    fn manifest_sync_lifecycle() {
        let root = std::env::temp_dir().join(format!("ragnamok-sync-test-{}", std::process::id()));
        let corpus = root.join("corpus");
        std::fs::create_dir_all(&corpus).expect("corpus dir");
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/IDX_Financial_Statements");
        for f in [
            "TLKM_Surat_Pernyataan_Q1.pdf",
            "BBCA_FinancialStatement-2025-I.pdf",
        ] {
            std::fs::copy(src.join(f), corpus.join(f)).expect("copy fixture");
        }
        let manifest_path = root.join("index_cache/chunks.json");

        let (m1, r1) = sync_corpus(&corpus, &manifest_path).expect("first sync");
        assert_eq!(m1.entries.len(), 2);
        assert!(m1.entries.iter().all(|e| e.error.is_none()));
        assert_eq!(r1.added, 2);
        assert!(r1.total_chunks > 0);
        assert!(manifest_path.exists());

        let (_, r2) = sync_corpus(&corpus, &manifest_path).expect("second sync");
        assert_eq!(r2.reused, 2, "unchanged files reuse stored chunks (D31)");
        assert_eq!(r2.added + r2.changed, 0);

        // Corrupt PDF is isolated as Failed, corpus survives.
        std::fs::write(corpus.join("broken.pdf"), b"bukan pdf sama sekali").expect("broken");
        let (m3, r3) = sync_corpus(&corpus, &manifest_path).expect("sync with broken");
        assert_eq!(m3.entries.len(), 3);
        assert_eq!(r3.failed, vec!["broken.pdf".to_string()]);

        // Deleting an indexed file makes read-only load fail closed.
        std::fs::remove_file(corpus.join("BBCA_FinancialStatement-2025-I.pdf"))
            .expect("delete bbca");
        assert!(load_corpus_chunks(&corpus, &manifest_path).is_err());

        // Re-sync drops the deleted entry; load succeeds with the rest.
        let (_, r4) = sync_corpus(&corpus, &manifest_path).expect("sync after delete");
        assert_eq!(r4.removed, 1);
        let chunks = load_corpus_chunks(&corpus, &manifest_path).expect("load after resync");
        assert!(!chunks.is_empty());
        assert!(chunks
            .iter()
            .all(|c| c.doc_id == "TLKM_Surat_Pernyataan_Q1.pdf"));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[tokio::test]
    async fn ensure_vectors_prunes_stale_ids_offline() {
        // D41: seed the SQLite store with one stale id; ensure_vectors must
        // prune it without any provider call (nothing missing).
        let dir = std::env::temp_dir().join(format!("ragnamok-prune-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("vectors.db");
        let config = Config {
            api_key: "key".to_string(),
            base_url: DEFAULT_BASE_URL.to_string(),
            embed_model: "m".to_string(),
            chat_model: DEFAULT_CHAT_MODEL.to_string(),
        };
        let store = crate::store::VectorStore::open(&path).expect("open store");
        store
            .reset(&crate::store::VectorInfo {
                model: "m".to_string(),
                prefix_version: PREFIX_VERSION,
                dim: 2,
            })
            .expect("seed schema");
        store.upsert("a", &[1.0, 0.0]).expect("upsert a");
        store.upsert("b", &[0.0, 1.0]).expect("upsert b");
        store.upsert("stale", &[9.0, 9.0]).expect("upsert stale");
        drop(store);
        let chunks = vec![chunk("a", "x"), chunk("b", "y")];
        let (store, newly) = ensure_vectors(&config, &chunks, &path)
            .await
            .expect("ensure offline");
        assert_eq!(newly, 0);
        assert_eq!(store.count().expect("count"), 2);
        let ids = store.ids().expect("ids");
        assert!(!ids.contains("stale"));
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[tokio::test]
    async fn ensure_vectors_resets_stale_prefix_store() {
        // Regression (caught by live smoke): a stale-prefix store whose
        // chunk ids still match must be reset, not silently reused.
        let dir = std::env::temp_dir().join(format!("ragnamok-stale-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("vectors.db");
        let config = Config {
            api_key: "key".to_string(),
            base_url: DEFAULT_BASE_URL.to_string(),
            embed_model: "m".to_string(),
            chat_model: DEFAULT_CHAT_MODEL.to_string(),
        };
        let store = crate::store::VectorStore::open(&path).expect("open store");
        store
            .reset(&crate::store::VectorInfo {
                model: "m".to_string(),
                prefix_version: PREFIX_VERSION - 1,
                dim: 2,
            })
            .expect("seed stale schema");
        store.upsert("a", &[1.0, 0.0]).expect("upsert");
        drop(store);
        let (store, newly) = ensure_vectors(&config, &[], &path)
            .await
            .expect("ensure with empty chunks");
        assert_eq!(newly, 0);
        assert_eq!(store.count().expect("count"), 0, "stale vectors dropped");
        assert_eq!(
            store
                .info()
                .expect("info")
                .expect("initialized")
                .prefix_version,
            PREFIX_VERSION
        );
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }

    fn xbrl_doc(entity: &str, facts: Vec<crate::ingest::XbrlFact>) -> crate::ingest::XbrlDocument {
        crate::ingest::XbrlDocument {
            doc_id: "TEST_2025_Q1_Instance.zip".to_string(),
            instance_file: "instance.xbrl".to_string(),
            entity_name: entity.to_string(),
            facts,
        }
    }

    fn fact(
        concept: &str,
        value: &str,
        start: Option<&str>,
        end: &str,
        dimensioned: bool,
    ) -> crate::ingest::XbrlFact {
        crate::ingest::XbrlFact {
            concept: concept.to_string(),
            value: value.to_string(),
            unit_ref: "IDR".to_string(),
            decimals: Some("-6".to_string()),
            period: crate::ingest::XbrlPeriod {
                start: start.map(str::to_string),
                end: end.to_string(),
                dimensioned,
            },
        }
    }

    #[test]
    fn router_answers_unique_dimensionless_fact() {
        let doc = xbrl_doc(
            "PT Bank Central Asia Tbk.",
            vec![
                fact("Assets", "1533763445000000", None, "2025-03-31", false),
                // Dimensioned duplicate must be ignored.
                fact("Assets", "999", None, "2025-03-31", true),
                fact(
                    "ProfitLoss",
                    "14146990000000",
                    Some("2025-01-01"),
                    "2025-03-31",
                    false,
                ),
            ],
        );
        let ans = route_xbrl(
            "Berapa total aset Bank Central Asia per 31 Maret 2025?",
            std::slice::from_ref(&doc),
        )
        .expect("routed");
        assert!(ans.contains("1.533.763.445.000.000"), "{ans}");
        assert!(ans.contains("Assets"), "{ans}");
        let ans2 = route_xbrl(
            "Berapa laba bersih Bank Central Asia pada triwulan I 2025?",
            &[doc],
        )
        .expect("duration routed");
        assert!(ans2.contains("14.146.990.000.000"), "{ans2}");
        assert!(ans2.contains("triwulan I 2025"), "{ans2}");
    }

    #[test]
    fn router_alias_and_rejections() {
        let doc = xbrl_doc(
            "PT Telkom Indonesia (Persero) Tbk",
            vec![fact("Assets", "299546000000000", None, "2025-03-31", false)],
        );
        // Telekomunikasi alias (D47-style) resolves to Telkom.
        assert!(route_xbrl(
            "Berapa total aset Telekomunikasi Indonesia per 31 Maret 2025?",
            std::slice::from_ref(&doc)
        )
        .is_some());
        // Unknown company -> None (falls through to RAG).
        assert!(route_xbrl(
            "Berapa total aset Bank Mandiri per 31 Maret 2025?",
            std::slice::from_ref(&doc)
        )
        .is_none());
        // No recognizable concept -> None.
        assert!(route_xbrl("Siapa direktur utama Bank Central Asia?", &[doc]).is_none());
    }

    #[test]
    fn router_ambiguous_values_rejected() {
        let doc = xbrl_doc(
            "PT Bank Central Asia Tbk.",
            vec![
                fact("Assets", "111", None, "2025-03-31", false),
                fact("Assets", "222", None, "2025-03-31", false),
            ],
        );
        assert!(route_xbrl(
            "Berapa total aset Bank Central Asia per 31 Maret 2025?",
            &[doc]
        )
        .is_none());
    }

    #[test]
    fn router_routes_english_concept_phrases() {
        // Regression (QA): holdout H15 ("Non-current assets Telkom …")
        // fell through to the slow LLM path instead of the XBRL router.
        let doc = xbrl_doc(
            "PT Telkom Indonesia (Persero) Tbk",
            vec![fact(
                "NonCurrentAssets",
                "236067000000000",
                None,
                "2025-03-31",
                false,
            )],
        );
        let ans = route_xbrl(
            "Non-current assets Telkom Indonesia per 31 Maret 2025 berapa?",
            std::slice::from_ref(&doc),
        )
        .expect("english phrase routed");
        assert!(ans.contains("236.067.000.000.000"), "{ans}");
        assert_eq!(
            detect_concept("Current assets GoTo per 31 Maret 2025?").map(|c| c.0),
            Some("CurrentAssets")
        );
        assert_eq!(
            detect_concept("Total assets GoTo per 31 Maret 2025?").map(|c| c.0),
            Some("Assets")
        );
        // Specific-first: "non-current" must not collapse to CurrentAssets.
        assert_eq!(
            detect_concept("noncurrent assets Telkom?").map(|c| c.0),
            Some("NonCurrentAssets")
        );
    }

    #[test]
    fn period_parsing_rules() {
        assert_eq!(
            parse_period_query("per 31 Maret 2025?"),
            Some(PeriodQuery::Instant("2025-03-31".to_string()))
        );
        assert_eq!(
            parse_period_query("pada triwulan IV 2025"),
            Some(PeriodQuery::Duration(
                "2025-10-01".to_string(),
                "2025-12-31".to_string()
            ))
        );
        assert_eq!(parse_period_query("berapa totalnya?"), None);
        assert_eq!(
            detect_concept("berapa aset tidak lancar?").map(|c| c.0),
            Some("NonCurrentAssets")
        );
        assert_eq!(
            detect_concept("berapa aset lancar?").map(|c| c.0),
            Some("CurrentAssets")
        );
        assert_eq!(
            detect_concept("berapa jumlah aset?").map(|c| c.0),
            Some("Assets")
        );
    }

    #[test]
    fn xbrl_cache_sync_lifecycle() {
        let root = std::env::temp_dir().join(format!("ragnamok-xbrl-test-{}", std::process::id()));
        let corpus = root.join("corpus");
        std::fs::create_dir_all(&corpus).expect("corpus dir");
        let src = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data/IDX_Financial_Statements/BBCA_2025_Q1_Instance.zip");
        std::fs::copy(&src, corpus.join("BBCA_2025_Q1_Instance.zip")).expect("copy fixture");
        let cache_path = root.join("index_cache/xbrl.json");

        let (docs, r1) = sync_xbrl(&corpus, &cache_path).expect("sync");
        assert_eq!(docs.len(), 1);
        assert_eq!(r1.added, 1);
        assert!(r1.facts > 100);
        let (_, r2) = sync_xbrl(&corpus, &cache_path).expect("resync");
        assert_eq!(r2.reused, 1);
        assert_eq!(
            load_xbrl_documents(&corpus, &cache_path)
                .expect("load")
                .len(),
            1
        );

        std::fs::remove_file(corpus.join("BBCA_2025_Q1_Instance.zip")).expect("delete zip");
        assert!(
            load_xbrl_documents(&corpus, &cache_path).is_err(),
            "stale index must fail closed"
        );
        std::fs::remove_dir_all(&root).expect("cleanup");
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
