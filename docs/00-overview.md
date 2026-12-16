# 00. Overview

> Reference status: this document describes the project's final state
> (system behavior through D52; decisions through D59) — the current
> position in this checkout is determined by `PROGRESS.md`.

## Goal
A small Rust + Rig CLI named `ragnamok` answering questions about a
collection of text-layer PDFs. Default corpus since D32: a sample of IDX
financial statements in `data/IDX_Financial_Statements/`; other corpora
are selected via `--dir`. Every answer always cites its source
(document, page).

## Learning goals (just as important as the product goal)
1. Understand the end-to-end RAG flow: extraction, chunking, embedding,
   ranking, search, generation, and evaluation.
2. Understand how a vector store works by reading Rig's code at the
   pinned version.

## Current scope
- Two CLI commands: `ingest` (syncs the index from the manifest) and
  `ask` (reads the index only; never syncs — D40).
- Vectors in `index_cache/vectors.db` (SQLite + sqlite-vec, D41),
  validated by model/prefix/dimension on every open. Corpus manifest
  `index_cache/chunks.json`, XBRL cache `index_cache/xbrl.json`.
- Citations are printed by code from the metadata of used
  chunks/instances, not by the LLM (D14); citation precision is guarded
  by D52.
- Mapped numeric questions (total assets, current/non-current assets,
  net income, revenue) are answered deterministically from corpus XBRL
  instances without an LLM (Phase 9/D37); everything else goes through
  the PDF RAG path.
- Dense-score abstain gate after the issuer filter, threshold **0.37**
  from live calibration (D48): below it, `ask` answers
  “Tidak ada di dokumen.” (“Not in the documents.”) without calling the
  chat model.

## Non-goals
- Web UI, authentication, multi-user, public deployment for the MVP.
  Web deployment is only a post-MVP consideration on top of the same
  CLI core (D26).
- Mass OCR. The selective OCR fallback (D38) covers only short documents
  (<10 pages, <10 extracted words); other text-less PDFs are skipped as
  `Failed` with a warning.
- External vector-database servers. The embedded store is enough for the
  current corpus scale (~10 thousand chunks), exact brute-force search.
- Fine-tuning as the main path (measured post-MVP experiments only, D25).
- “Just in case” abstraction: a new trait only when there are two real
  implementations.
