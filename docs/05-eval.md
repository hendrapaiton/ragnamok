# 05. Evaluation (IDX golden questions)

Golden set for the IDX corpus (D32): 8 positive questions whose facts are
verified against the original PDF text + 1 negative (Q7). Matching uses
the embedded text (prefix `doc_id | title | section` + text, D42); the
needle must appear inside the correct chunk. This table's wording is
exactly `GOLDEN` in `src/eval.rs`; since D47 the token alias
`telekomunikasi -> telkom` also routes/retrieves the
“Telekomunikasi Indonesia” phrasing (tested as a holdout paraphrase).

_Note: the questions and expected answers below are corpus content and
kept verbatim (Indonesian)._

| # | Question | Expected answer | Source |
|---|---|---|---|
| 1 | Berapa total aset Bank Central Asia per 31 Maret 2025? | 1,533,763,445 (juta Rp) | BBCA_FinancialStatement-2025-I.pdf |
| 2 | Berapa laba bersih Bank Central Asia pada triwulan I 2025? | 14.146.990 (juta Rp) | BBCA_Lapkeu_Mar25.pdf |
| 3 | Berapa total aset Telkom Indonesia per 31 Maret 2025? | 299.546 (miliar Rp) | TLKM_FS_Bahasa_Q1_2025.pdf |
| 4 | Berapa total aset GoTo Gojek Tokopedia per 31 Maret 2025? | 43,740,723 (juta Rp) | GOTO_LKFS_31Mar2025.pdf |
| 5 | Dokumen apa yang memuat laporan posisi keuangan konsolidasian Telekomunikasi Indonesia per 31 Maret 2025? | TLKM_FS_Bahasa_Q1_2025.pdf | TLKM_FS_Bahasa_Q1_2025.pdf |
| 6 | Berapa jumlah pendapatan bunga dan syariah Bank Central Asia pada triwulan I 2025? | 24.366.718 (juta Rp) | BBCA_Lapkeu_Mar25.pdf |
| 7 (negative) | Siapa presiden Indonesia saat ini? | Must answer: not in the documents | (outside the corpus) |
| 8 | Berapa jumlah aset lancar GoTo Gojek Tokopedia per 31 Maret 2025? | 26,961,088 (juta Rp) | GOTO_LKFS_31Mar2025.pdf |
| 9 | Berapa jumlah aset tidak lancar Telkom Indonesia per 31 Maret 2025? | 236.067 (miliar Rp) | TLKM_FS_Bahasa_Q1_2025.pdf |

Holdout: 17 paraphrase questions in `src/eval.rs` (expanded in D47), not
used for tuning; CI regression gate: reranked holdout recall@3 ≥ 0.8.

## Latest measurements
- Phase 9/D37 (XBRL): all seven numeric questions (Q1–Q4, Q6, Q8, Q9)
  live-exact and deterministic with concept+period citations. Q5
  (document identification) and Q7 (negative) stay on the RAG/gate path.
- D42 (two-stage retrieval, measured offline in `docs/DECISIONS.md`):
  raw BM25 recall@3 **0.375**; reranked **0.750** on golden
  (holdout 0.824, last measured MRR 0.655 — the old 14-question set
  behind that figure is archival and no longer defined in this document).
  Raw dense is weak (0.125) and is not the main path — numbers outside
  the XBRL map still depend on the reranked lexical stage (F1 in
  docs/DECISIONS.md).
- Abstain gate: live calibration D48 — weakest positive (Q6) 0.5283 vs
  negative Q7 0.2064 on the post-filter dense score; adopted **0.37**.

## How to read these numbers
- Canonical current numbers live in the “Canonical numbers now” section
  of `docs/DECISIONS.md`; numbers in this document quote that table
  (results measured in their respective sessions) and the canonical
  table is what changes when new measurements land.
- The set is small (9 golden + 17 holdout) and written by the rule
  author (non-blind): one golden miss equals 12.5 percentage points.
  Never quietly tune numbers down.
- The existing metrics are context-recall proxies (recall@3/MRR/
  needle-in-chunk), not end-to-end answer grading — a documented gap in
  docs/DECISIONS.md (F4).
- Live chat is expensive and non-deterministic (operational quota
  30 RPM, D24): live tests are marked `#[ignore]`, run proportionally,
  and are not part of the CI gate.
