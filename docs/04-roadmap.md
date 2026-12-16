# 04. Roadmap

Rule: one phase per session. A phase is done only when every criterion
is met and `scripts/verify.sh` is green. Then stop and ask the user.
This document is the single roadmap: official per-phase criteria and
their execution order (after Prerequisites).

> **Statuses in this document are reference statuses, not this
> checkout's progress.** The *done* / *gate not reached* labels on each
> phase below describe the final state the project once reached
> (system behavior through D52; decisions in `docs/DECISIONS.md`
> through D59) before the repository was reset to start from zero
> (D55/D56). This checkout starts at Phase 0 and has completed none of
> the phases — the current execution position is always determined by
> `PROGRESS.md` (its checkboxes), not by the labels in this document.

## Prerequisites
- `poppler-utils` installed (`pdftotext`, `pdffonts`) — the corpus gate
  in `verify.sh` needs them.
- Default corpus in `data/IDX_Financial_Statements/` (8 PDFs + 3 XBRL
  instances, see `02-corpus.md`); other corpora via `--dir`.
- Toolchain pinned in `rust-toolchain.toml`; `Cargo.lock` committed and
  used by verify (`--locked`).

## Execution order for Phases 0–4 (working steps)
0. **Prerequisites:** poppler installed; `git init` so `Cargo.lock` can
   be committed from day one; corpus verified by `check_corpus.sh`.
1. **Scaffold:** `cargo init` in the project folder (no new subfolder);
   Rig pinned `=0.47.2` with minimal features verified by `rig-scout`
   (D7/D15); anti-unwrap lint active; one Rig example compiles.
2. **PDF extraction:** two crates compared on 3 files against the
   `pdftotext -layout` oracle — mixed columns and table order recorded;
   `pdf-extract` chosen (D8/D20). `ingest --dump` prints text per page.
3. **Golden set:** from the dumps, per-document questions are added to
   `05-eval.md`, each verified against its original text (D17/D21).
4. **Chunking:** chunks per section/page with metadata
   `doc_id`/`title`/`page`/`section`, stable-hash `chunk_id` (D19);
   `ingest --dump-chunks` prints a per-document summary.
5. **Baseline before dense:** plain BM25 (tokenization D23) measured
   against the golden set as the comparator (D16) — hybrid only when
   the data supports it.
6. **Embedding + retrieval:** all chunks embedded through the Rig
   provider, cache validated by model/prefix/dimension (D19);
   `ask --retrieve-only` prints chunks + scores + sources. The abstain
   threshold is calibrated from positives vs the negative (Q7) for use
   in Phase 4.
7. **Answering:** `Agent` answers only from context; deterministic
   citations from metadata (D14); abstention without the LLM when the
   score is below threshold. `ask "<question>"` prints the answer plus
   a source list.

## Phase 0: Scaffold — done
- `cargo init`, Rig pinned `=0.47.2` with **`default-features = false`**
  + only the needed features verified by `rig-scout` (D7/D15).
- `serde_json` feature `float_roundtrip`; clippy lints
  `unwrap_used`/`expect_used = "deny"` + `allow-unwrap-in-tests` (D15).
- One Rig example from the pinned version's doc-tests compiles.
- The `scripts/verify.sh` created in this phase includes a consistency
  check of numbers against the canonical table in `docs/DECISIONS.md`
  ("Canonical numbers now") for current claims, exempting historical
  numbers labeled with an era/D-number (precedence rules are in that
  canonical section).
Criteria: `cargo build` + `scripts/verify.sh` green; `main.rs` has
`ingest` and `ask` subcommands.

## Phase 1: PDF to text — done
- `ingest.rs` reads one PDF → `Vec<PageText>` (page number + text).
- At least two PDF crates compared on 3 files against the
  `pdftotext -layout` oracle: `pdf-extract` chosen (D8/D20), plain and
  per-column extraction provided, per-page selection for table pages (D35).
- The golden set is built from dump text, verified per fact (D17/D21).
Criteria: every corpus file reads without panicking; tests ensure the
golden facts of `05-eval.md` exist in extracted text.

## Phase 2: Chunk + metadata — done (genericized again in Phase 6)
- Generic chunker: coordinate-based column extraction, line packing
  ≤500 chars, detected headings, cover title; metadata
  `doc_id`/`title`/`page`/`section`; sliding-window fallback when
  structure detection fails.
- Stable FNV-1a `chunk_id` over `(doc_id, page, section, index, text)` (D19).
Criteria: unit tests check golden facts appear in the right chunk with
the right metadata; `chunk_id` stable; `ingest --dump-chunks` prints a
summary.

## Phase 3: Embedding and retrieval (no LLM) — done
- Plain BM25 baseline measured first (D16/D23), pure tokenization in
  `retrieval.rs` with no new dependencies.
- All chunks embedded through the Rig provider; cache/index validated by
  model+prefix+dimension on load — stale caches are rebuilt (D19).
- `ask --retrieve-only` prints top chunks + scores + sources.
- Abstain threshold calibrated from the golden set (positives vs
  negative Q7).
Criteria: the correct chunk enters the top-3 (recall@3) and MRR is
reported; the BM25-vs-dense table is compared before any hybrid is taken.

## Phase 4: Answers with citations — done
- The Rig `Agent` answers only from code-supplied context; citations are
  **deterministic**, printed from used-chunk metadata, not by the LLM (D14).
- Score-based abstention: below threshold, `ask` answers “not in the
  documents” without calling the LLM.
- Since D52 citations are narrowed to chunks containing figures quoted
  in the answer (fallback to all used chunks, never zero).
Criteria: out-of-corpus questions are abstained by the score gate;
every citation matches its source metadata exactly.

## Phase 5 (stretch): Pure Rust — done as an audit
- `rig-candle` 0.47.2 is completion, not embedding; the optional local
  path via `rig-fastembed` (feature `local-embed`, off by default) was
  measured strong on the early corpus but did not become the production
  path (D29, `docs/08-fase5-audit.md`).
- Fine-tuning only if the baseline shows domain-language mismatch; the
  golden set must never enter training data (D25) — not triggered.
- Web deployment is post-MVP only, when D26's conditions are met.

## Phase 6: Generic corpus + manifest sync — done (D31)
- One generic chunker for every text-layer PDF; metadata
  `doc_id`+`title`; citations `doc_id, hal. N` (D14 stands).
- `--dir` selects the corpus (default `data/IDX_Financial_Statements/`).
  *Since D40 sync lives only in `ingest`*; `ask` is read-only and rejects
  an unindexed/wrong `--dir`.
- Generic-chunker quality gate: BM25 recall@3 ≥ 0.90 on that era's
  measurement corpus (measured 0.971; dense 0.912; the single Q4 miss
  recorded in D31).

## Phase 7: IDX corpus retrieval tuning — gate not reached (D33/D34)
Company-name titles, chunks 1200→500 chars, context switched to dense:
dense recall@3 0.375, BM25 0.125 — below the 0.50 target. The phase
stopped at its gate and was carried forward, not quietly closed.

## Phase 8: Table pages — gate not reached (D35)
Per-page extraction selection via a numeric-ratio sweep {0.15; 0.12;
0.08}, threshold 0.08 adopted: BM25 0.250, dense fell to 0.250. Carried
forward into the XBRL spike (D36, `docs/10-xbrl-spike.md`).

## Phase 9: XBRL numeric path — done (D37)
Ingests `*_Instance.zip` (`zip` + `quick-xml`), `xbrl.json` cache,
deterministic company×concept×period router; outside the patterns →
RAG path.
Criteria: all seven golden numeric questions live-exact with
instance+concept+period citations — met 7/7.

## Post-Phase 9 — done in sequence (D38–D52)
Selective OCR (D38), rename to `idx-rag` (D39), sync only in `ingest`
(D40), SQLite+sqlite-vec vector DB (D41), two-stage retrieval + holdout
(D42), permissions/ownership policy (D43), full `--dir` isolation on
both paths (D46/D47), “Telekomunikasi→telkom” alias (D47), abstain
threshold 0.37 (D48), chat model `z-ai/glm-5.3-flash` (D49), local P0/P1
benchmarks (D50/D51), QA resolution on citation precision + chat retry (D52).

## Current and open status
Running behavior follows D38–D52 (details in `docs/DECISIONS.md`). Last
measured: reranked golden recall@3 0.750 / holdout 0.824; XBRL 7/7
exact; `verify.sh` green at the last QA session.
Open as documented limitations, not hidden defects: small non-blind
measurement set (F5), no automated end-to-end answer gate (F4), raw
dense weak for numbers outside the XBRL map (F1).
