# Ragnamok

A small Rust + Rig (`rig =0.47.2` pinned) CLI RAG for answering questions
about a collection of text-bearing PDFs — default corpus: a sample of IDX
financial statements in `data/IDX_Financial_Statements/` (8 PDFs + 3 XBRL
instances; other corpora via `--dir`). Every answer cites its source
(document, page); mapped numeric questions are answered **deterministically
from XBRL instances without an LLM**.

This project is also a vehicle for learning to become a Rig contributor:
one phase per session, Rig APIs always verified against the pinned source
(`rig-scout`), and the `scripts/verify.sh` gate must be green before a
phase counts as done. **The official roadmap (Phases 0–9 + post-Phase-9
D38–D52) is complete** in this checkout — status and open limitations are
recorded in `PROGRESS.md` and `docs/DECISIONS.md` (D1–D70).

## How it answers (three layers)

1. **Deterministic XBRL** — mapped numeric questions (total assets,
   current/non-current assets, net income, interest income) are answered
   by code from the corpus XBRL instances: unique per
   company × concept × period, with instance+concept+period citations.
   Outside the patterns → layer 2.
2. **Abstention gate** — best dense score after the issuer filter below
   the calibrated threshold (0.3921) ⇒ “Tidak ada di dokumen.” (“Not in
   the documents.”), without calling the LLM.
3. **LLM answer from context** — two-stage context (4 reranked lexical
   chunks + 2 dense, max. 6); citations are printed **by code** from the
   metadata of the chunks actually used (narrowed to chunks containing
   figures quoted in the answer).

## Prerequisites & quick start

- Rust with the pinned toolchain (`rust-toolchain.toml`, 1.99.0),
  `poppler-utils` (`pdftotext`, `pdffonts`, `pdftoppm`); optional
  `tesseract-ocr` for the OCR fallback.
- Copy the env template and fill in the NVIDIA key (mode 600, enforced by
  the verify gate):

  ```bash
  cp .env.example .env && chmod 600 .env   # set NVIDIA_API_KEY
  ```

- First run, sync the manifest and embed the corpus (about ±12 minutes —
  372 embedding requests through the 2 s/request limiter, 30 RPM budget):

  ```bash
  cargo run -- ingest
  ```

## Main commands

```
scripts/verify.sh                  # permissions, fmt, clippy, test, build, corpus
cargo run -- ingest                # sync manifest + XBRL, embed chunks missing vectors
cargo run -- ingest --no-embed     # sync manifest/XBRL only (no provider calls)
cargo run -- ask "<question>"      # answer from the index (read-only; never syncs, D40)
cargo run -- ask --retrieve-only "<question>"   # top-5 dense + scores + sources
cargo run -- ask --eval x          # BM25 vs reranked vs dense + holdout + XBRL + timings
cargo run -- ask --eval --bm25-only x            # offline sections only
cargo run -- --dir <other-corpus> ask "<question>"
```

Ingest diagnostics: `--dump <file.pdf> [--columns]` (text per page),
`--dump-chunks` (chunking summary per document), `--dump-chunks-json <path>`
(JSON export of chunks for audits). Local benchmark: `cargo bench`
(`benches/perf.rs`, needs `index_cache/chunks.json` from `ingest`).

> `ask` only reads the index built by `ingest`. A `--dir` that is not
> indexed (or changed since indexing) is rejected with “run ingest first” —
> no silent syncing on the read path.

## Measured quality (current IDX corpus — mind the caveats)

| Path | Result |
|---|---|
| XBRL numeric golden | **7/7 exact**, deterministic |
| Raw BM25 (golden) | recall@3 0.375 · MRR 0.292 |
| Issuer-filtered dense (golden) | recall@3 0.250 · MRR 0.299 |
| Reranked holdout (17 questions, CI gate ≥ 0.8) | **0.294 — FAIL, documented** |
| Local benchmark (optimized) | build 116 ms · search 5.47 ms/q · reranked 6.05 ms/q |

Acknowledged open limitations (details in the F-series of
`docs/DECISIONS.md`): the measurement sets are small and non-blind; there
is no automated end-to-end answer-quality gate (metrics are
context-recall proxies); numbers outside the XBRL concept map remain weak
in retrieval; citations are precise per quoted figure, not per claim.
Two lexical-rerank variants were measured to *hurt* recall and rejected —
the lexical stage keeps BM25 order as-is.

## Code structure

| File | Responsibility |
|---|---|
| `src/main.rs` | CLI (`clap`), `ingest`/`ask` orchestration, prints answers+citations |
| `src/ingest.rs` | PDF extraction (plain/columns/per-page mixed/selective OCR), generic chunker, XBRL parser |
| `src/rag.rs` | env config, manifest sync + XBRL cache, NVIDIA embedding via Rig, XBRL router, chat agent |
| `src/store.rs` | embedded vector store SQLite+sqlite-vec (`index_cache/vectors.db`), exact cosine |
| `src/retrieval.rs` | tokenizer, BM25, top-100 rerank stage, issuer filter, two-stage context |
| `src/eval.rs` | golden 9 questions + holdout 17 questions, recall@3/MRR metrics |

Local state (never committed): `index_cache/` (chunk manifest, XBRL cache,
`vectors.db`), `.env`. The corpus under `data/` is read-only for agents.

## Document map (`docs/`, in reading order)

00 overview · 01 architecture · 02 corpus · 03 Rig notes ·
04 roadmap (per-phase criteria + execution order; completion/gate-stop
recorded there) · 05 evaluation · 06 NVIDIA models & RPM budget ·
07 host resources · 08 Phase 5 audit · 09 study notes ·
10 XBRL spike · `DECISIONS.md` (decision log D1–D70)

Agent support files live in `AGENTS.md` (the main rules) and `.opencode/`
(agents: `rig-scout`, `reviewer`, `tutor`; commands: `next`, `phase-done`,
`verify`, `explain`; optional skills).
