# Decisions

Format: ID, decision, brief reason, rejected alternative.
This document was concisely rewritten from scratch (D55); old decision
numbers are kept so cross-references in other documents stay valid.

## Foundations
- **D1 Rig framework** — used for embedding, the early vector store, and
  chat. Alternative: hand-rolled HTTP to the provider (rejected: learning
  Rig is the point).
- **D2 Early vector store** — in-memory for early phases (later D41).
- **D3 Phase 3–4 provider** — NVIDIA API through Rig's OpenAI-compatible
  provider, key from the environment (revised 2026-12-09 by user decision).
  The local Ollama alternative stays documented. Reason: a GPU-less host,
  API latency ±40 ms (docs/07-host-resources.md).
- **D6 Language** — code, comments, identifiers, and commit messages in
  English; explanations to the user in Indonesian. *(Documentation also
  switched to English on 2026-12-16 by user instruction; explanations to
  the user remain Indonesian.)*
- **D7 Pinned Rig version `=0.47.2`** — verified from registry source, not
  memory (docs/03). Alternative: a floating version (rejected: fast-changing API).
- **D8 PDF crate `pdf-extract = "=0.12.1"`** — benchmark result against the
  `pdftotext -layout` oracle on 3 test files (columns, table order).
- **D11 Local skills** — only `security-audit` in `.opencode/skills/`;
  UI/web/copywriting skills removed at the user's request (irrelevant to a
  Rust CLI). Alternative: keep everything (rejected: keep it small).
- **D12 Local `.opencode/` binaries removed** — binary copies and
  `node_modules` are not PATH-active binaries, ±515 MB.
- **D15 Minimal & reproducible Phase 0** — `default-features = false` +
  only needed features, `serde_json/float_roundtrip`, clippy lints
  `unwrap_used`/`expect_used = "deny"` (+ allowed in tests), lockfile used
  by verify. Alternative: Rig default features (rejected: drags in the
  coding-agent binary).
- **D18 Scripts & `.gitignore`** — the corpus check tests poppler first,
  searches `*.pdf` case-insensitively and recursively under `data/`;
  `index_cache/`, `models/`, `.env` are never committed.
- **D22 Phase 0 prerequisites & verify order** — permissions gate first,
  then fmt/clippy/test/build/corpus, all stopping at the first failure.
- **D24 RPM budget 40/minute** — operational 30 RPM (2-second limiter),
  embedding batches of 32 texts/request, 429 retries through the limiter
  (docs/06-nvidia-models-rpm.md).
- **D30 Ponytail + grilling skills added** — per user choice for
  simplicity discipline and plan interrogation.
- **D43 Permission/ownership policy** — the user-running project tree:
  folders 755, files 644, only `scripts/*.sh` executable, nothing
  world-writable, `.env` must be 600/400; enforced as verify's first step.
- **D60 Phase 1 dependencies (re-execution)** — `pdf-extract =0.12.1` (D8;
  reconfirmed on a 3-file benchmark vs the `pdftotext -layout` oracle:
  pdf-extract word recall 0.999–1.000 vs lopdf 0.936–0.941 and 0 words on
  GOTO), `anyhow` (canonical stack, error context), `euclid =0.20.5`
  type-only (`Transform2D`) for pdf-extract's `OutputDev`. Rejected
  alternatives: `lopdf` as a project dependency (benchmark result above;
  used only in scratch outside the repo) and hand-computed transform
  matrices (error-prone `post_transform` ordering).
- **D61 TLS + `input_type` transport (Phase 3 live)** — Rig facade features
  become `["reqwest", "rustls"]`: without a TLS stack, `rig-reqwest` is
  active with no features at all and every HTTPS request fails
  (`error sending request`) — proven by a healthy network (curl 200) vs
  empty `cargo tree` features. NVIDIA rejects embeddings without
  `input_type` for asymmetric models (400, D9): solved with an
  `HttpMiddleware` verified by `rig-scout` on the pinned source —
  `before_request_body` injects `input_type` only for the `/embeddings`
  path, with two parameterized instances (`passage` for documents via the
  builder, `query` for `embed_text`) because both request shapes are
  identical at the transport layer. Rejected alternative: one full
  `HttpClientExt` wrapper — the middleware is the shortest verified path
  (official body hook + `with_middleware`).
- **D62 Phase 4 answer strategy** — Rig facade feature `agent` added
  (required for `AgentBuilder`; thin `rig-agent` with no HTTP client of
  its own). Answer context = top-4 BM25 chunks; abstain gate = best dense
  score with the Phase-3 threshold **0.3759** (the 0.37 recalibration is
  D48 on the final pipeline, not Phase 4). Chat model via `.chat()`, not
  `.completion()` (D10); the agent is built with
  `AgentBuilder::new(model).preamble(…).build()` (synchronous, without
  the nonexistent `client.agent()` in 0.47.2); answers via
  `agent.prompt(…).await.output()` with max. 3× linear-backoff retry
  (D52). Citations/the `Sumber:` list are printed by code from metadata
  (D14) and narrowed to chunks containing quoted figures (D52).
- **D63 Phase 5 re-audit (re-execution)** — fresh experiment on today's IDX
  corpus (not the pre-D32-era numbers in `docs/08` section 1): local
  `rig-fastembed` MultilingualE5Small (384d) measured recall@3 **0.000** /
  MRR **0.007** vs remote NVIDIA 0.125/0.054 and BM25 0.250/0.126 on the
  same chunks; full embed 264 s vs 12m22s remote (D24 limiter) but
  quality and the compressed score margin (0.89–0.93) are not
  production-worthy. Local is not a project dependency at all (smaller
  than D29's feature-gated-off) until an offline need truly appears.
  `rig-candle` 0.47.2 re-verified as completion, not embedding.
  Fine-tuning stays untriggered (D25: numeric/exact failures, not
  language mismatch). Deployment stays deferred (D26 unmet). Details:
  addendum in `docs/08` section 5.
- **D64 Phase 7 results (stopped at its gate)** — cover titles are now the
  company name (`PT … Tbk`, `extract_title` v2, `CHUNKER_VERSION=2`,
  `PREFIX_VERSION=2`), measured on the IDX corpus: BM25 recall@3 stays
  0.250 but MRR 0.126→**0.233**; dense recall@3 0.125→**0.250** and MRR
  0.054→**0.214**. The 0.50 gate is **not reached** by either method —
  the phase is declared stopped at its gate (not quietly closed). The
  title change is **kept** because both methods improved. Answer context
  stays BM25 (highest MRR; the historical D34 dense-switch rationale does
  not apply to this measurement). The abstain threshold is recalibrated
  for the prefix-v2 distribution: midpoint (0.5878; 0.2457) = **0.4167**,
  replacing Phase 3's 0.3759. The 1200→500 chunk change is not repeated:
  this project's chunker has been 500 since Phase 2 (the historical D33
  endpoint).
- **D65 Phase 8 results (stopped at its gate, mixed extraction kept)** —
  per-page extraction selection: table-like pages (numeric-token ratio ≥
  threshold on plain text) use plain extraction, others coordinate
  columns (`read_pdf_mixed`, `CHUNKER_VERSION=3`). BM25 sweep on today's
  pipeline: threshold 0.15 → recall@3 0.375/MRR 0.268; **0.12 →
  0.375/0.292**; 0.08 → 0.375/0.286 (Phase-7 columns-only: 0.250/0.233).
  Adopted **0.12** (best MRR; the gap to 0.08 is within one-rank noise).
  Dense at 0.12: recall@3 stays 0.250, MRR 0.214→**0.297**. The 0.50 gate
  is still not reached — the phase stops at its gate and numeric work
  carries forward to the XBRL spike/path (Phase 9, D36/D37). Mixed
  extraction is **kept** (dominant on both methods). Context stays BM25.
  Abstain threshold recalibrated: (0.5384; 0.2457) → **0.3921**.
  `ensure_vectors` now prunes stale-id vectors from the cache (the
  manifest is the source of truth; since Phase 8 the cache holds exactly
  11,893).
- **D66 Post-Phase-9 slice 1 (D38+D41)** — selective OCR (D38) installed:
  documents <10 pages & <10 extracted words fall back to
  `pdftoppm`+`tesseract` OCR (`ind+eng` when available); anything else
  stays an isolated `Failed`, no mass OCR. The vector store moves to
  SQLite+sqlite-vec (`src/store.rs`, D41): vec0 schema
  `float[dim] distance_metric=cosine`, model|prefix|dim-signed meta
  validated on open, one-time migration from the legacy JSON cache
  (renamed `.json.migrated`, then discarded) — 11,893 vectors migrated
  with no re-embedding, DB 97 MB vs JSON 272 MB, dense/eval numbers
  identical (f32 storage). The vec0 KNN cap of 4096/query is clamped in
  `VectorStore::search`. The JSON cache is retired as the source of
  truth (only the migration import path remains). Dependencies:
  `rusqlite =0.32` bundled + `sqlite-vec =0.1.9` per D41.
- **D67 Post-Phase-9 slice 2 (D42/D46/D47/D48)** — answer context is now
  two-stage (D42): 4 lexical + 2 dense filled to 6, deduplicated; dense
  ranking and the abstain gate are read **after the issuer filter**
  (detection from `PT …` title core tokens, telekomunikasi→telkom alias;
  D47). Two lexical-rerank variants over BM25 top-100 were measured and
  **rejected** (coverage v1 and issuer/phrase v2 both lowered golden
  recall@3 0.375→0.125; bounded boosts cannot lift rank-~400 table
  rows) — the lexical stage keeps BM25 order. The 17-paraphrase holdout
  is written as the CI regression gate: measured recall@3 **0.294 →
  gate ≥0.8 FAIL on this pipeline** (the reference 0.824 was reached
  with their chunker v9; the holdout is never used for tuning). Full
  `--dir` isolation (D46) is already satisfied by the Phase 6/9
  mechanisms (set+hash validation on both paths, fail-closed); this
  slice closes the issuer-filter gap at the gate. D48 recalibration on
  the filtered pipeline: weakest positive 0.5384 vs Q7 0.2457 →
  threshold remains **0.3921**. Cover titles are truncated to the
  `PT … Tbk` span (`CHUNKER_VERSION=4`, `PREFIX_VERSION=3`). Two live
  bugs fixed: a stale-prefix store is now reset immediately (not
  silently reused, with a regression test), and per-batch embedding
  retries 3× with backoff (provider 502 during a 12-minute re-embed).
- **D68 Post-Phase-9 slice 3 (D50/D51) + D52 sweep** — local `Instant`
  timings per section in `--eval` (D50, no new dependency; kept separate
  from quality metrics). Criterion `=0.8.2` benchmark in
  `benches/perf.rs` (the D51 exception; source modules included via
  `#[path]`, no new lib target), measured on this host (optimized,
  11,893 chunks): BM25 index build **116 ms**, search-all **5.47 ms/q**,
  reranked **6.05 ms/q** — same order as the D51 reference numbers
  (123 ms / 3.24 / 1.86) on a different corpus/chunker. Final D38–D52
  sweep: every decision is implemented in this checkout except two
  documented limits — the D42 reranker rejected by measurement (D67)
  and the holdout gate ≥0.8 FAIL (0.294; needs a chunker redesign of
  the v9 class, outside post-Phase-9 scope without a new roadmap
  decision). The other D52 items (per-figure citations, anti-speculation
  preamble, max. 3× chat retry, accepting the non-blind set as the F5
  limitation) have been in place since their respective phases.

## Data & corpus
- **D4 Metadata prefix** — embedded text is always
  `[doc_id | title | section] text`; a table fragment without context
  cannot identify its document.
- **D5 Metadata from document content**, not file names (the two can differ).
- **D13 Per-document chunk headers** — *retired*: replaced by the D31 generic chunker.
- **D19 Chunk & cache identity** — `chunk_id` FNV-1a over
  `(doc_id, page, section, index, text)`; cache key
  hash(text+model+prefix_version) + model/dimension validation; stale
  caches are rebuilt.
- **D20 Phase 1 extraction benchmark** — evidence for D8 (poppler oracle).
- **D27 Per-column extraction for section pages** — later generalized by D31.
- **D31 Full generic corpus + manifest sync** — one generic chunker for
  every text-layer PDF; `ingest` syncs from `index_cache/chunks.json`
  (file hash + `CHUNKER_VERSION`): new/changed are processed, deleted
  dropped, corrupt/text-less → `Failed`; one active corpus. The dual
  old+generic path was rejected (it defeated full-generic measurement).
- **D32 Dataset replaced by IDX Financial Statements** — on the user's
  instruction; the previous corpus was permanently deleted from disk.
  Golden set + check_corpus adjusted. Early numeric-retrieval trials
  were poor (BM25 0.000/dense 0.125) → work continued into Phases 7–9,
  not sync mechanics.
- **D35 Table pages** — per-page extraction (tables→plain) via a numeric
  ratio sweep {0.15; 0.12; 0.08}; 0.08 adopted; quality gate not reached
  (BM25 0.250, dense fell to 0.250) → XBRL spike.
- **D38 Selective OCR fallback** — only documents <10 pages with <10
  extracted words; anything else is `Failed` + warning. Mass OCR rejected.
- **D39 App renamed to `idx-rag`** — Cargo package + clap command name
  changed; README/AGENTS/issue-draft titles aligned.
- **D40 Sync only in `ingest`** — `ask`/`--retrieve-only`/`--eval` are
  read-only and reject a mismatched `--dir`; one bad PDF never fails
  the corpus.
- **D41 SQLite + sqlite-vec vector database** — `index_cache/vectors.db`,
  `rusqlite 0.32` (bundled) + `sqlite-vec =0.1.9`, exact search.
  Alternatives: external server (needs a process), heavier stores,
  in-memory JSON (retired).

## Retrieval & answering
- **D9 Embedding model** — `nvidia/nemotron-3.5-embed-1b`, 2048d verified
  live; other shortlist candidates were not callable on the account
  (410/404). Asymmetric → local `input_type` wrapper (an upstream issue
  draft was prepared separately; the file is not kept in this repo).
- **D10 Chat model** — `.chat()` not `.completion()`; the original model
  `bolt-e4b` later DEGRADED (see D49).
- **D14 Deterministic citations + score abstention** — citations come
  from used-chunk metadata printed by code, not the LLM; below the score
  threshold `ask` abstains without calling the model. Reason: an LLM can
  invent page numbers, and prompt compliance is not a gate.
- **D16 BM25 baseline before hybrid** — small corpus: plain BM25 without
  new dependencies suffices; hybrid only when the data supports it.
- **D17 Golden-set gate** — golden-set expansion must finish before
  metrics are measured; recall@3 and MRR are always reported together.
- **D21 Golden-set expansion belongs to Phase 1** — its raw material is
  that phase's own extraction text, verified per fact.
- **D23 BM25 tokenization** — Unicode lowercase, token = maximal
  alphanumeric run, no stopwords/stemming in the baseline; document
  codes split per hyphen segment.
- **D28 Early Phase 4 strategy** — context from BM25, gate from dense
  cosine; equal-weight RRF rejected by measurement (it hurt BM25, gate
  not separable). *Revised by D34/D42 for the IDX corpus.*
- **D33 Phase 7 IDX tuning** — company-name titles (`PT…Tbk`), 500-char
  chunks, dense context: the 0.50 gate was not reached (dense 0.375)
  and the phase was declared stopped at its gate.
- **D34 Context from dense ranking** — revision of D28 for the IDX corpus
  (then: dense 0.375 > BM25 0.125). *Superseded by D42 for context selection.*
- **D42 Two-stage retrieval** — lexical reranker over 100 candidates +
  context of 4 lexical + 2 dense = 6; RRF removed; chunker v9, thousand-
  separator tokenizer, section-carrying prefix v3, issuer filter. Golden
  raw BM25 0.375 → reranked 0.750; 17-question holdout, CI gate ≥ 0.8.
  Limitations: non-blind set, mostly numeric; post-D42 dense is weak.
- **D45 XBRL router “jumlah aset”** — concepts are compared against
  instance concepts; that natural phrasing now routes to `"Assets"`
  (display label stays “Total aset”), with a route test.
- **D46 Full `--dir` isolation** — the RAG path validates `all`, the XBRL
  path validates source archives under `--dir`; empty/partial folders
  are rejected.
- **D47 Follow-up audit acceptance** — abstain gate after the issuer
  filter, content-hash XBRL isolation, `telekomunikasi -> telkom` alias.
- **D48 Abstain threshold 0.37** — live calibration: weakest positive
  0.5283 vs negative 0.2064, midpoint 0.3674 adopted as 0.37.
- **D49 Chat model `z-ai/glm-5.3-flash`** — measured live replacing the
  DEGRADED model; 404/504 candidates on the same account rejected with
  evidence.
- **D50 P0 benchmark** — local `Instant` timings on the eval path (no new
  dependencies), kept separate from quality evaluation.
- **D51 P1 benchmark** — `criterion = "=0.8.2"` as a dev-dependency +
  `benches/perf.rs`; results: build 123 ms, search_all 3.24 ms/q,
  reranked 1.86 ms/q (optimized). Alternative: hand-rolled harness
  (rejected: no statistics).
- **D52 QA resolution (2026-12-15)** — citations narrowed to chunks
  containing quoted figures (fallback never zero), anti-speculation
  preamble for numbers, chat retry max. 3× linear backoff through the
  limiter, live gate tests rewritten to follow the D42 flow; Notes-column
  artifacts and the non-blind set accepted as documented.

## XBRL numeric path
- **D36 XBRL spike viable** — structured instances, explicit period
  contexts, consistent decimals/units, DEI names entities
  (docs/10-xbrl-spike.md); per-entry downloads of ±450 KB via HTTP range,
  not the full 3.7 GB ZIP.
- **D37 Phase 9 XBRL path** — ingests `*_Instance.zip` (`zip` +
  `quick-xml`), `xbrl.json` cache, dimension-less-context parser,
  company×concept×period router, numeric answers printed by code without
  an LLM; outside patterns → RAG path. Met: 7/7 golden numeric questions
  live-exact.

## Phase 5 (stretch)
- **D25 Fine-tuning deferred** — only post-MVP experiments if the baseline
  shows domain-language mismatch; the golden set must never enter
  training data. The gate did not trigger (docs/08-fase5-audit.md).
- **D26 Vercel deployment post-MVP** — only with a pre-embedded index
  artifact, a private corpus outside git, and 40 RPM quota protection at
  a public endpoint.
- **D29 Phase 5 audit results** — `candle` 0.47.2 = completion, not
  embedding; local `fastembed` optional and feature-gated (off by
  default), gate margin too thin for the production path
  (docs/08-fase5-audit.md).

## Repository & documentation governance
- **D44 Active docs mirror the code** — dated documents are archives;
  current truth is read from active docs + this DECISIONS log.
- **D53 Old-corpus reference cleanup** — all documentation rewritten in
  current terminology by user decision; searches for old terms = 0.
- **D54 External-workflow reference cleanup** — Phase 6 notes now cite
  only D31 in this document; no decision content changed.
- **D55 Full `docs/` rewrite from scratch** — by user decision: all
  documents rewritten cleanly in current terminology (historical numbers
  kept with source labels, long archives summarized per finding); D1–D54
  numbers kept as cross-reference anchors.
- **D56 Repository reset to start from 0** — by user decision: the old
  execution roadmap merged into `docs/04-roadmap.md` (one roadmap);
  `docs/` renumbered gap-free (06 NVIDIA models, 07 host, 08 Phase 5
  audit, 09 study notes, 10 XBRL spike); `AGENTS.md`, `PROGRESS.md`, and
  `README.md` created new as AI-agent support files with a Phase 0
  starting checklist. All old-number references updated.
- **D57 Agents & skills rebuilt slim** — by user decision:
  `.opencode/agents/` rewritten lean (`rig-scout`, `reviewer`, `tutor`)
  aligned with today's AGENTS.md; `.opencode/commands/` aligned
  (`next`, `phase-done`, `verify`, `explain`). The old skill set (big
  multi-file bundle) was replaced by five single-file project-language
  skills: `satu-fase`, `verifikasi-rig`, `jaga-sederhana`, `tanya-kritis`,
  `keamanan-lokal`. D11/D30 above are now historical.
- **D58 Superpowers stays an OpenCode plugin** — by user decision: the
  plugin is declared in the root `opencode.json` (V2 `plugins` format),
  not as local skills in `.opencode/skills/` (D57 stands for local
  project skills). Verified: `opencode plugin check` reports
  `superpowers 522986d (current)` on OpenCode v2.5.1.
- **D59 Superpowers plugin pinned exactly** — by user decision: the
  plugin entry in `opencode.json` is now locked to
  `#522986dabe61efd8bee711a6ffe30df679cf6195` (the exact commit verified
  in D58), not floating with upstream HEAD. Reason: aligned with the
  project's exact-pin philosophy (D7/D15) — agent behavior must not
  change silently via upstream updates; updates happen only through a
  deliberate hash change + a fresh `opencode plugin check`.
  Alternative: leave it floating (rejected: not reproducible across machines).

- **D69 Project renamed to `ragnamok`** — by user decision (2026-12-16,
  after the QA session): Cargo package + clap command name, display
  titles (README, AGENTS.md, docs/00, docs/09), and internal temp-file
  prefixes now say `ragnamok`; D39's `idx-rag` name is superseded.
  Historical mentions (D39 entry, dated session logs, the backup-archive
  path) stay verbatim. Alternative: keep `idx-rag` because the default
  corpus is IDX statements (rejected: the tool is corpus-generic since
  D32, and the checkout directory is already `ragnamok`). Same session,
  the three minor QA findings were fixed: blank questions are rejected
  locally before any provider call (`validate_question`); citations are
  restricted to the questioned issuer's chunks (`issuer_pool`, falling
  back to all context); the XBRL router also matches English concept
  phrases (`non-current assets`, `current assets`, `total assets`,
  `net profit/income`, `interest income`) plus `aset total`/`total
  aktiva`, specific-first. Regression tests:
  `blank_question_rejected_locally`,
  `issuer_pool_filters_other_issuers_with_fallback`,
  `router_routes_english_concept_phrases`.

- **D70 Licensed under MIT** — by user decision (2026-12-16): a root
  `LICENSE` file (MIT, copyright Hendra Dwi Saputra) plus
  `license = "MIT"` in `Cargo.toml` so crates.io-style tooling reads
  the same terms. Alternative: no license file (rejected: default
  all-rights-reserved blocks reuse/forking).

## Open limitations (F-series)

Codes F1/F3/F4/F5 are used in `docs/04`, `docs/05`, and `docs/09` for
these documented limitations (F2 is used nowhere):

- **F1 Raw dense is weak for numbers** — numeric questions outside the
  XBRL map are not lifted by raw dense scores; the main paths are
  lexical reranking + deterministic XBRL (D37/D42).
- **F3 Citation precision is per-figure only** — citations are narrowed
  to chunks containing quoted figures (D52), not yet to per-claim precision.
- **F4 No end-to-end answer gate yet** — existing metrics are
  context-recall proxies (recall@3/MRR/needle-in-chunk), not automated
  end-to-end answer grading.
- **F5 Small, non-blind measurement set** — 9 golden + 17 holdout written
  by the rule author (D42); one golden miss equals 12.5 percentage points.

## Canonical numbers now

One home for current numbers. Numbers inside the D entries above are
historical records from when each decision was taken; this table is
canonical for “now” — when new measurements land, change the numbers
here (plus the decision entry if the policy changed); other documents
just link here through their D reference. **Precedence:** if a quoted
number in another document's prose differs from this table, the quote
is wrong and must be corrected to the table — the table is never
corrected to follow a quote, except on the basis of a new
measurement/decision entry as its source. Numbers in historical
narratives labeled with an era and their D-number (e.g. Phase 7
measurements in `docs/04-roadmap.md`) are records of that time, not
current claims, and are exempt from this precedence. One-line summaries
in skill/command/agent frontmatter descriptions are bound by the same
precedence surface: useful for discovery, not a source of values.
Automated checking of this rule is part of Phase 0's criteria in
`docs/04-roadmap.md` (`scripts/verify.sh` created in that phase),
alongside today's standing manual reviewer check.

| Item | Current value | Source |
|---|---|---|
| Rig | `=0.47.2`, `default-features = false` | D7/D15 |
| Embedding model | `nvidia/nemotron-3.5-embed-1b`, 2048d | D9 |
| Chat model | `z-ai/glm-5.3-flash` | D49 |
| API budget | 40 RPM hard; operational 30 RPM, embedding batches of 32 texts | D24 |
| Default corpus | 8 PDFs + 3 XBRL Q1 2025 instances, ±9,853 chunks | D32/D37 |
| Raw BM25 (golden) | recall@3 0.375 | D42 |
| Two-stage reranked (D42) | golden 0.750; holdout 0.824; CI holdout gate ≥ 0.8 | D42 |
| Raw IDX dense | 0.125 — weak for numbers, not the main path | D42 |
| XBRL path | 7/7 golden numeric questions live-exact | D37 |
| Abstain threshold | 0.37 (calibration: weakest positive 0.5283 vs negative 0.2064) | D48 |
| Local bench | index build 123 ms; search_all 3.24 ms/q; reranked 1.86 ms/q | D51 |
