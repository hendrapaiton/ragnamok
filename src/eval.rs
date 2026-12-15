//! Golden-set evaluation (docs/05-eval.md): recall@3 and MRR of a ranking
//! function over the corpus chunks. Pure measurement — this module never
//! changes retrieval behavior.

use crate::ingest::Chunk;

/// One golden question. `needle: None` marks the negative question (Q7),
/// which is excluded from recall/MRR and used for abstain calibration.
pub struct GoldenQuestion {
    pub id: &'static str,
    pub question: &'static str,
    pub expected_file: &'static str,
    pub needle: Option<&'static str>,
}

/// The 9 golden questions for the IDX corpus (docs/05-eval.md, D32).
pub const GOLDEN: &[GoldenQuestion] = &[
    GoldenQuestion {
        id: "Q1",
        question: "Berapa total aset Bank Central Asia per 31 Maret 2025?",
        expected_file: "BBCA_FinancialStatement-2025-I.pdf",
        needle: Some("1,533,763,445"),
    },
    GoldenQuestion {
        id: "Q2",
        question: "Berapa laba bersih Bank Central Asia pada triwulan I 2025?",
        expected_file: "BBCA_Lapkeu_Mar25.pdf",
        needle: Some("14.146.990"),
    },
    GoldenQuestion {
        id: "Q3",
        question: "Berapa total aset Telkom Indonesia per 31 Maret 2025?",
        expected_file: "TLKM_FS_Bahasa_Q1_2025.pdf",
        needle: Some("299.546"),
    },
    GoldenQuestion {
        id: "Q4",
        question: "Berapa total aset GoTo Gojek Tokopedia per 31 Maret 2025?",
        expected_file: "GOTO_LKFS_31Mar2025.pdf",
        needle: Some("43,740,723"),
    },
    GoldenQuestion {
        id: "Q5",
        question: "Dokumen apa yang memuat laporan posisi keuangan konsolidasian Telekomunikasi Indonesia per 31 Maret 2025?",
        expected_file: "TLKM_FS_Bahasa_Q1_2025.pdf",
        needle: Some("laporan posisi keuangan"),
    },
    GoldenQuestion {
        id: "Q6",
        question: "Berapa jumlah pendapatan bunga dan syariah Bank Central Asia pada triwulan I 2025?",
        expected_file: "BBCA_Lapkeu_Mar25.pdf",
        needle: Some("24.366.718"),
    },
    GoldenQuestion {
        id: "Q7",
        question: "Siapa presiden Indonesia saat ini?",
        expected_file: "",
        needle: None,
    },
    GoldenQuestion {
        id: "Q8",
        question: "Berapa jumlah aset lancar GoTo Gojek Tokopedia per 31 Maret 2025?",
        expected_file: "GOTO_LKFS_31Mar2025.pdf",
        needle: Some("26,961,088"),
    },
    GoldenQuestion {
        id: "Q9",
        question: "Berapa jumlah aset tidak lancar Telkom Indonesia per 31 Maret 2025?",
        expected_file: "TLKM_FS_Bahasa_Q1_2025.pdf",
        needle: Some("236.067"),
    },
];

fn normalized(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// A chunk is the correct hit for a question when it comes from the
/// expected file and its embedded text contains the needle
/// (whitespace-normalized, case-insensitive — docs/02 pitfall 4).
fn is_hit(chunk: &Chunk, q: &GoldenQuestion) -> bool {
    match q.needle {
        None => false,
        Some(needle) => {
            chunk.file == q.expected_file
                && normalized(&chunk.embedded_text()).contains(&normalized(needle))
        }
    }
}

pub struct QuestionResult {
    pub id: &'static str,
    /// 1-based rank of the first correct chunk, `None` on a miss.
    pub hit_rank: Option<usize>,
}

pub struct EvalReport {
    pub per_question: Vec<QuestionResult>,
    pub recall_at_3: f64,
    pub mrr: f64,
}

/// Evaluate a ranking function: `rank` maps question text to chunk ids in
/// ranked order. Negative questions are skipped.
pub fn evaluate<F: Fn(&str) -> Vec<String>>(chunks: &[Chunk], rank: F) -> EvalReport {
    let by_id: std::collections::HashMap<&str, &Chunk> =
        chunks.iter().map(|c| (c.chunk_id.as_str(), c)).collect();
    let mut per_question = Vec::new();
    let mut hits_at_3 = 0usize;
    let mut rr_sum = 0.0f64;
    let mut positives = 0usize;
    for q in GOLDEN.iter().filter(|q| q.needle.is_some()) {
        positives += 1;
        let ranked = rank(q.question);
        let hit_rank = ranked
            .iter()
            .position(|id| by_id.get(id.as_str()).is_some_and(|c| is_hit(c, q)));
        let hit_rank = hit_rank.map(|p| p + 1);
        if let Some(r) = hit_rank {
            if r <= 3 {
                hits_at_3 += 1;
            }
            rr_sum += 1.0 / r as f64;
        }
        per_question.push(QuestionResult { id: q.id, hit_rank });
    }
    EvalReport {
        recall_at_3: hits_at_3 as f64 / positives.max(1) as f64,
        mrr: rr_sum / positives.max(1) as f64,
        per_question,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(id: &str, file: &str, text: &str) -> Chunk {
        Chunk {
            chunk_id: id.to_string(),
            doc_id: file.to_string(),
            title: "T".to_string(),
            file: file.to_string(),
            page: 1,
            section: None,
            text: text.to_string(),
        }
    }

    #[test]
    fn metrics_math_on_synthetic_ranking() {
        // Q1 correct chunk "q1hit" at rank 2; Q2..Q9 miss everywhere
        // except Q2 hit at rank 1 via a dedicated id.
        let chunks = vec![
            chunk(
                "q1hit",
                "BBCA_FinancialStatement-2025-I.pdf",
                "total 1,533,763,445",
            ),
            chunk("q2hit", "BBCA_Lapkeu_Mar25.pdf", "laba 14.146.990"),
            chunk("other", "X.pdf", "tidak terkait"),
        ];
        let report = evaluate(&chunks, |q| {
            if q.contains("total aset Bank Central Asia") {
                vec!["other".to_string(), "q1hit".to_string()]
            } else if q.contains("laba bersih Bank Central Asia") {
                vec!["q2hit".to_string()]
            } else {
                vec!["other".to_string()]
            }
        });
        assert_eq!(report.per_question.len(), 8, "Q7 negative excluded");
        assert_eq!(report.per_question[0].hit_rank, Some(2));
        assert_eq!(report.per_question[1].hit_rank, Some(1));
        assert_eq!(report.per_question[2].hit_rank, None);
        // recall@3 = 2/8, MRR = (1/2 + 1)/8.
        assert!((report.recall_at_3 - 0.25).abs() < 1e-9);
        assert!((report.mrr - 1.5 / 8.0).abs() < 1e-9);
    }

    #[test]
    fn golden_set_shape() {
        assert_eq!(GOLDEN.len(), 9);
        assert_eq!(GOLDEN.iter().filter(|q| q.needle.is_none()).count(), 1);
        assert_eq!(GOLDEN[6].id, "Q7");
    }
}
