# 02. Corpus (IDX Financial Statements — sample)

The default corpus since D32 (2026-12-09) is a sample of the public
dataset **Azzindani/IDX_Financial_Statements** (CC BY 4.0) in
`data/IDX_Financial_Statements/`:

- 8 quarterly-I-2025 financial-statement PDFs from issuers BBCA, GOTO and
  TLKM, plus 3 XBRL `*_Instance.zip` files of the same issuers (Phase 9/D37),
  selected per file from the dataset's `Financial_Statement_2025_Q2.zip`
  (the full dataset is 128 GB; the host had only ±5 GB free, so only this
  sample was downloaded — see `docs/10-xbrl-spike.md` for how).
- One GOTO cover letter without a text layer was discarded from the
  sample; the full dataset is available at
  https://huggingface-proxy.pages.dev/datasets/Azzindani/IDX_Financial_Statements
- Total indexed: ±9,853 generic chunks (measured during an audit-session
  ingest).

## Structure of each document
- Financial-position reports, profit/loss, cash flows, and notes —
  **bilingual** Indonesian/English side by side on each page.
- Multi-column number tables (account, note, current period, prior
  period, English equivalent) — values in millions/billions of rupiah.
- 60–230 pages per document.

## Measured pitfalls
1. **Two bilingual columns:** plain extraction mixes the columns; generic
   column extraction (D31) helps, but letter-tracked headings arrive as
   one-letter fragments — rejoined during rendering
   (`join_spaced_letters`).
2. **Numeric questions are hard to retrieve from PDFs:** date/number
   tokens dominate BM25 and the company name is absent from title
   prefixes — raw BM25 recall@3 0.375 on the IDX golden set. That is why
   mapped numeric questions are answered from XBRL (D37), not PDF
   retrieval.
3. **Some dataset files are small cover letters/checklists** — light
   junk that also gets chunked; manual corpus curation still helps.
4. Indonesian thousand separators (`.`) and English ones (`,`) appear
   side by side; golden needle matching normalizes whitespace only.

## Corpus history (archive)
The project's original corpus (15 documents, permanently deleted on the
user's instruction in D32) was replaced by the D31 generic chunker and
then the IDX dataset (D32). Extraction facts from that era are recorded
historically in `docs/DECISIONS.md` (D1–D31) and `docs/09-study-notes.md`.
Directories under `data/` are read-only for agents.
