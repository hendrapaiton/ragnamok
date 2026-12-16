//! Pure lexical retrieval (no model calls): tokenizer (D23, adjusted by
//! D42) and an Okapi BM25 index over chunk embedded texts.
//!
//! Rules are deliberately plain: Unicode lowercase, tokens are maximal
//! alphanumeric runs (thousand separators between digits stay inside the
//! token), no stopwords, no stemming. Section tokens count three times in
//! total (BM25F-style boost, docs/01): once from the embedded-text prefix
//! and twice from this explicit boost.

use crate::ingest::Chunk;
use std::collections::HashMap;

/// Tokenize text: lowercase, then maximal alphanumeric runs. A `.` or `,`
/// between two digits (thousand separator) is part of the token, so
/// `1.533.763.445` and `43,740,723` stay whole.
pub fn tokenize(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.to_lowercase().chars().collect();
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut prev_digit = false;
    for (i, &c) in chars.iter().enumerate() {
        if c.is_alphanumeric() {
            cur.push(c);
            prev_digit = c.is_ascii_digit();
        } else if (c == '.' || c == ',')
            && prev_digit
            && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit())
        {
            cur.push(c);
        } else {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            prev_digit = false;
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

const K1: f64 = 1.2;
const B: f64 = 0.75;

/// Inverted-free BM25 scorer: per-document term counts are small (corpus
/// ~10k chunks), so scoring iterates documents directly.
pub struct Bm25Index {
    term_counts: Vec<HashMap<String, usize>>,
    doc_len: Vec<usize>,
    doc_freq: HashMap<String, usize>,
    avg_len: f64,
}

impl Bm25Index {
    /// Build from chunks: tokens of `embedded_text()` plus two extra copies
    /// of the section tokens (three in total, see module docs).
    pub fn build(chunks: &[Chunk]) -> Bm25Index {
        let mut term_counts = Vec::with_capacity(chunks.len());
        let mut doc_len = Vec::with_capacity(chunks.len());
        let mut doc_freq: HashMap<String, usize> = HashMap::new();
        let mut total_len = 0usize;
        for chunk in chunks {
            let mut counts: HashMap<String, usize> = HashMap::new();
            let bump = |tok: &str, counts: &mut HashMap<String, usize>| {
                *counts.entry(tok.to_string()).or_insert(0) += 1;
            };
            for tok in tokenize(&chunk.embedded_text()) {
                bump(&tok, &mut counts);
            }
            if let Some(section) = &chunk.section {
                for _ in 0..2 {
                    for tok in tokenize(section) {
                        bump(&tok, &mut counts);
                    }
                }
            }
            total_len += counts.values().sum::<usize>();
            for tok in counts.keys() {
                *doc_freq.entry(tok.clone()).or_insert(0) += 1;
            }
            doc_len.push(counts.values().sum());
            term_counts.push(counts);
        }
        let avg_len = if chunks.is_empty() {
            0.0
        } else {
            total_len as f64 / chunks.len() as f64
        };
        Bm25Index {
            term_counts,
            doc_len,
            doc_freq,
            avg_len,
        }
    }

    fn idf(&self, df: usize) -> f64 {
        let n = self.term_counts.len() as f64;
        ((n - df as f64 + 0.5) / (df as f64 + 0.5) + 1.0).ln()
    }

    fn score(&self, query: &[String], doc: usize) -> f64 {
        let dl = self.doc_len[doc] as f64;
        let mut score = 0.0;
        for tok in query {
            let Some(&tf) = self.term_counts[doc].get(tok) else {
                continue;
            };
            let df = self.doc_freq.get(tok).copied().unwrap_or(0);
            let idf = self.idf(df);
            let tf = tf as f64;
            let denom = tf + K1 * (1.0 - B + B * dl / self.avg_len.max(1.0));
            score += idf * tf * (K1 + 1.0) / denom;
        }
        score
    }

    /// Ranked `(chunk_index, score)` descending; score ties keep the lower
    /// chunk index first (deterministic). Zero-score docs are excluded.
    pub fn search(&self, query: &str) -> Vec<(usize, f64)> {
        let tokens = tokenize(query);
        let mut hits: Vec<(usize, f64)> = (0..self.term_counts.len())
            .map(|i| (i, self.score(&tokens, i)))
            .filter(|&(_, s)| s > 0.0)
            .collect();
        hits.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        hits
    }
}

/// Core issuer tokens of a company name: tokenized, alias-normalized
/// (`telekomunikasi` → `telkom`), legal stopwords removed, sorted+unique.
/// When a `pt` token is present, only tokens from it onwards count, so
/// verbose cover titles ("Dokumen ini merupakan dokumen resmi PT …")
/// still yield the clean issuer core.
pub fn issuer_core_tokens(name: &str) -> Vec<String> {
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
    let toks = tokenize(name);
    let start = toks.iter().position(|t| t == "pt").unwrap_or(0);
    let mut core: Vec<String> = toks[start..]
        .iter()
        .map(|t| {
            if t == "telekomunikasi" {
                "telkom".to_string()
            } else {
                t.clone()
            }
        })
        .filter(|t| !STOP.contains(&t.as_str()))
        .collect();
    core.sort();
    core.dedup();
    core
}

/// Detect the issuer named in a question by matching chunk-title core
/// token sets (largest set wins). `None` means no issuer filter applies.
pub fn detect_issuer(question: &str, chunks: &[Chunk]) -> Option<Vec<String>> {
    let q_tokens: std::collections::HashSet<String> =
        issuer_core_tokens(question).into_iter().collect();
    let mut best: Option<Vec<String>> = None;
    for chunk in chunks {
        let core = issuer_core_tokens(&chunk.title);
        if core.is_empty() || !core.iter().all(|t| q_tokens.contains(t)) {
            continue;
        }
        if best.as_ref().is_none_or(|b| core.len() > b.len()) {
            best = Some(core);
        }
    }
    best
}

pub fn chunk_matches_issuer(chunk: &Chunk, issuer: &[String]) -> bool {
    issuer_core_tokens(&chunk.title) == issuer
}

/// The chunks belonging to `core`'s issuer; falls back to all chunks when
/// no issuer is given or nothing matches (never an empty pool). Used to
/// keep citations on-issuer (QA fix: Q5 listed BBCA sources).
pub fn issuer_pool<'a>(chunks: &'a [Chunk], core: Option<&[String]>) -> Vec<&'a Chunk> {
    match core {
        Some(core) => {
            let matched: Vec<&Chunk> = chunks
                .iter()
                .filter(|c| chunk_matches_issuer(c, core))
                .collect();
            if matched.is_empty() {
                chunks.iter().collect()
            } else {
                matched
            }
        }
        None => chunks.iter().collect(),
    }
}

/// Second-stage lexical ranking (D42): the BM25 top-100 candidate stage.
/// Two measured rerank variants (coverage-based v1, issuer/phrase-boost
/// v2) both *degraded* golden recall@3 on this corpus (0.375 → 0.125):
/// bounded multiplicative boosts shuffle the top-10 adversely and cannot
/// lift low-BM25 table rows (rank ~400) into the top-3. The lexical stage
/// therefore keeps BM25 order — the two-stage *structure* (4 lexical +
/// dense fill, issuer-filtered dense gate) is D42's retained value here.
pub fn reranked_search(index: &Bm25Index, chunks: &[Chunk], question: &str) -> Vec<(usize, f64)> {
    let _ = chunks;
    index.search(question).into_iter().take(100).collect()
}

/// Merge two-stage context (D42): first 4 reranked-lexical chunk indices,
/// then dense hits (by chunk id) filling up to 6, deduplicated.
pub fn two_stage_context(
    reranked: &[(usize, f64)],
    dense: &[(String, f64)],
    chunks: &[Chunk],
) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    let mut seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for (i, _) in reranked.iter().take(4) {
        if seen.insert(*i) {
            out.push(*i);
        }
    }
    let id_to_idx: std::collections::HashMap<&str, usize> = chunks
        .iter()
        .enumerate()
        .map(|(i, c)| (c.chunk_id.as_str(), i))
        .collect();
    for (id, _) in dense {
        if out.len() >= 6 {
            break;
        }
        if let Some(&idx) = id_to_idx.get(id.as_str()) {
            if seen.insert(idx) {
                out.push(idx);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(doc_id: &str, section: Option<&str>, text: &str) -> Chunk {
        Chunk {
            chunk_id: doc_id.to_string(),
            doc_id: doc_id.to_string(),
            title: "T".to_string(),
            file: doc_id.to_string(),
            page: 1,
            section: section.map(str::to_string),
            text: text.to_string(),
        }
    }

    #[test]
    fn tokenize_rules() {
        assert_eq!(
            tokenize("Total Aset 1.533.763.445 (juta Rp)"),
            vec!["total", "aset", "1.533.763.445", "juta", "rp"]
        );
        assert_eq!(tokenize("43,740,723"), vec!["43,740,723"]);
        // Separator not between digits splits; hyphens split doc codes.
        assert_eq!(tokenize("hal. 5"), vec!["hal", "5"]);
        assert_eq!(
            tokenize("BBCA_Lapkeu_Mar25 bandung-40133"),
            vec!["bbca", "lapkeu", "mar25", "bandung", "40133"]
        );
        assert_eq!(
            tokenize("KONSOLIDASIAN béaya"),
            vec!["konsolidasian", "béaya"]
        );
    }

    #[test]
    fn bm25_ranks_by_term_frequency() {
        let chunks = vec![
            chunk(
                "a.pdf",
                None,
                "aset lancar aset lancar aset lancar besar sekali",
            ),
            chunk("b.pdf", None, "aset lancar"),
            chunk("c.pdf", None, "tidak relevan sama sekali"),
        ];
        let index = Bm25Index::build(&chunks);
        let hits = index.search("aset lancar");
        assert_eq!(hits.first().map(|h| h.0), Some(0));
        assert!(hits.iter().all(|h| h.0 != 2), "zero-score doc excluded");
        assert!(hits.len() >= 2);
    }

    #[test]
    fn section_boost_outweighs_single_body_occurrence() {
        let chunks = vec![
            chunk("s.pdf", Some("Aset Lancar"), "isi lain sama sekali"),
            chunk("b.pdf", None, "aset lancar sekali"),
        ];
        let index = Bm25Index::build(&chunks);
        let hits = index.search("aset lancar");
        assert_eq!(
            hits.first().map(|h| h.0),
            Some(0),
            "section tokens counted 3x total should win"
        );
    }

    #[test]
    fn search_is_deterministic() {
        let chunks = vec![
            chunk("a.pdf", None, "aset lancar"),
            chunk("b.pdf", None, "aset lancar"),
        ];
        let index = Bm25Index::build(&chunks);
        assert_eq!(index.search("aset"), index.search("aset"));
    }

    fn titled(doc: &str, title: &str, text: &str) -> Chunk {
        Chunk {
            chunk_id: doc.to_string(),
            doc_id: doc.to_string(),
            title: title.to_string(),
            file: doc.to_string(),
            page: 1,
            section: None,
            text: text.to_string(),
        }
    }

    #[test]
    fn issuer_detection_and_matching() {
        let chunks = vec![
            titled("bbca.pdf", "PT Bank Central Asia Tbk", "laporan"),
            titled("tlkm.pdf", "PT Telkom Indonesia (Persero) Tbk", "laporan"),
        ];
        let detected = detect_issuer(
            "Berapa total aset Bank Central Asia per 31 Maret 2025?",
            &chunks,
        )
        .expect("bbca detected");
        assert!(chunk_matches_issuer(&chunks[0], &detected));
        assert!(!chunk_matches_issuer(&chunks[1], &detected));
        // Telekomunikasi alias resolves to Telkom.
        let detected = detect_issuer("Berapa total aset Telekomunikasi Indonesia?", &chunks)
            .expect("telkom alias detected");
        assert!(chunk_matches_issuer(&chunks[1], &detected));
        assert!(detect_issuer("berita hari ini apa?", &chunks).is_none());
    }

    #[test]
    fn issuer_pool_filters_other_issuers_with_fallback() {
        // Regression (QA): Q5 citations listed BBCA chunks although the
        // question named Telekomunikasi Indonesia.
        let chunks = vec![
            titled("bbca.pdf", "PT Bank Central Asia Tbk", "laporan"),
            titled("tlkm.pdf", "PT Telkom Indonesia (Persero) Tbk", "laporan"),
            titled(
                "tlkm2.pdf",
                "PT Telkom Indonesia (Persero) Tbk",
                "laporan lain",
            ),
        ];
        let telkom = detect_issuer("laporan posisi keuangan Telekomunikasi Indonesia", &chunks)
            .expect("telkom detected");
        let pool = issuer_pool(&chunks, Some(&telkom));
        assert_eq!(pool.len(), 2);
        assert!(pool.iter().all(|c| c.file.starts_with("tlkm")));
        // No issuer / no match: fall back to everything, never empty-handed.
        assert_eq!(issuer_pool(&chunks, None).len(), 3);
        let unknown = vec!["bankgaransi".to_string()];
        assert_eq!(issuer_pool(&chunks, Some(&unknown)).len(), 3);
    }

    #[test]
    fn reranked_search_preserves_bm25_order() {
        // Measured decision (see reranked_search docs): boost variants
        // degraded golden recall@3, so the lexical stage is BM25 top-100
        // in BM25 order.
        let chunks = vec![
            titled("a.pdf", "PT Bank Central Asia Tbk", "aset lancar besar"),
            titled("b.pdf", "PT Lain Tbk", "aset lain"),
        ];
        let index = Bm25Index::build(&chunks);
        let bm25 = index.search("aset lancar");
        let reranked = reranked_search(&index, &chunks, "aset lancar");
        assert_eq!(reranked.len(), bm25.len().min(100));
        assert_eq!(reranked.first().map(|r| r.0), bm25.first().map(|r| r.0));
    }

    #[test]
    fn two_stage_context_merges_to_six_deduped() {
        let chunks = vec![
            titled("a", "T", "x"),
            titled("b", "T", "x"),
            titled("c", "T", "x"),
            titled("d", "T", "x"),
            titled("e", "T", "x"),
            titled("f", "T", "x"),
        ];
        let reranked: Vec<(usize, f64)> = (0..5).map(|i| (i, 5.0 - i as f64)).collect();
        let dense: Vec<(String, f64)> = vec![
            ("a".to_string(), 0.9), // already in lexical top-4: skipped
            ("f".to_string(), 0.8),
            ("e".to_string(), 0.7),
        ];
        let ctx = two_stage_context(&reranked, &dense, &chunks);
        assert_eq!(ctx, vec![0, 1, 2, 3, 5, 4]);
    }
}
