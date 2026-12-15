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
}
