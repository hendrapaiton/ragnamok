# PROGRESS — current status (read this first)

Last updated: 2026-12-16 — **Post-Phase-9 (D38–D52) complete**: slice 3
(D50 timings + D51 criterion) installed and measured; final per-decision
sweep in the Session log (D68). Two documented limitations remain open:
the D42 reranker rejected by measurement, the holdout gate FAIL (0.294).
`verify.sh` green. README polished to the final state; the roadmap is
complete and further decisions belong to the user. (The start-from-zero
reset, repository reorganization D55/D56, consistency audits
S1–S9/B1–B3/R1–R7, and the exact Superpowers plugin pin D59 remain
recorded in the Session log.)

## Phase status

> **Read status in two layers — do not confuse them.**
> - **Current position (this checkout): started from 0.** The checkboxes
>   below are the only execution-progress marker in this checkout; at
>   present Post-Phase-9 (D38–D52) is complete; the roadmap is exhausted,
>   awaiting the user's decision.
> - **Reference status (`docs/04-roadmap.md`): the final state the
>   project once reached** before the repository was reorganized to
>   start from zero (D55/D56) — system behavior recorded through D52,
>   decisions through D59. The *done* / *stopped at its gate* labels in
>   `docs/04` and the finished behavior described in `docs/00`–`docs/10`
>   are archives of that reference target, **not** signs that the
>   related phase was done in this checkout.

- [x] **Phase 0: Scaffold** — done in this checkout (see Session log)
      *(reference docs/04: done)*
- [x] Phase 1: PDF to text — done in this checkout (see Session log)
      *(reference: done)*
- [x] Phase 2: Chunk + metadata — done in this checkout (see Session log)
      *(reference: done, genericized again in Phase 6)*
- [x] Phase 3: Embedding and retrieval (no LLM) — done in this
      checkout (see Session log) *(reference: done)*
- [x] Phase 4: Answers with citations — done in this checkout (see
      Session log) *(reference: done)*
- [x] Phase 5 (stretch): Pure Rust — done as an audit in this checkout
      (see Session log) *(reference: done as an audit)*
- [x] Phase 6: Generic corpus + manifest sync — done in this checkout
      (see Session log) *(reference: done)*
- [x] Phase 7: IDX corpus retrieval tuning — **stopped at its gate**
      (see Session log; reference: stopped at its gate)
- [x] Phase 8: Table pages — **stopped at its gate** (see Session log;
      reference: stopped at its gate)
- [x] Phase 9: XBRL numeric path — done in this checkout (see Session
      log) *(reference: done)*

Post-Phase-9 (D38–D52) was completed sequentially in this checkout in
3 slices (see Session log). The official roadmap ends here.

Per-phase criteria: `docs/04-roadmap.md`. Working rules: `AGENTS.md`.

## Start-from-zero checklist (Phase 0) — done
- [x] `rustc`/`cargo` available; toolchain pinned (`rust-toolchain.toml`)
- [x] `poppler-utils` installed (`pdftotext`, `pdffonts`)
- [x] `git init` already done
- [x] Default corpus present in `data/IDX_Financial_Statements/` and
      `scripts/check_corpus.sh` green
- [x] `cargo init` in this folder (no new subfolder)
- [x] `rig = "=0.47.2"` + `default-features = false` in `Cargo.toml`;
      `cargo fetch`; API verified by `rig-scout` from registry source
- [x] Anti-unwrap/anti-expect lints active (D15); `Cargo.lock` committed
- [x] `main.rs` has `ingest` + `ask` subcommands (empty)
- [x] `scripts/verify.sh` green, then stop and ask the user

## Session log
- 2026-12-16: **MIT license added (D70).** Root `LICENSE` (MIT,
  copyright Hendra Dwi Saputra) + `license = "MIT"` in `Cargo.toml`.
  `verify.sh` ALL GREEN.
- 2026-12-16: **Renamed to `ragnamok` (D69) + QA minor findings fixed.**
  Cargo package/clap name `idx-rag` → `ragnamok`, display titles
  (README, AGENTS.md, docs/00, docs/09) and temp prefixes updated;
  historical D39/session-log mentions kept verbatim. Fixes, each with
  a red-first regression test: blank questions rejected locally
  (`validate_question`, no provider 400); citations restricted to the
  questioned issuer (`retrieval::issuer_pool` with all-context
  fallback — live Q5 `Sumber:` now TLKM-only, BBCA gone); XBRL router
  matches English concept phrases + `aset total`/`total aktiva`
  (specific-first) — live H15 now answered deterministically from
  XBRL (`236.067.000.000.000 IDR`) instead of the slow LLM path.
  Binary verified: `Usage: ragnamok`, Q1 regression exact,
  `verify.sh` ALL GREEN. Stopping here per user instruction order
  (rename first, then the minor fixes).
- 2026-12-16: **QA session for `ask` (user request, no code changes).**
  Live matrix against the built index: XBRL golden Q1/Q2/Q3/Q4/Q6/Q8/Q9
  all exact (7/7, deterministic — Q1 repeated byte-identical); Q7
  negative abstains (`Tidak ada di dokumen.`); Q5 RAG answer names the
  correct file/page (its `Sumber:` list also includes two off-issuer
  BBCA chunks — citation-precision noise, answer itself correct);
  holdout paraphrase H1 routes to XBRL, H15 (English phrasing) is not
  XBRL-routed and answers correctly via the LLM path only after >60 s.
  Edge cases: missing question → clap exit 2; nonexistent/empty
  `--dir` → fail-closed exit 1; empty question reaches the provider
  and fails with its 400 (no local blank check — minor defect).
  `--retrieve-only` Q5 top hit 0.7777 TLKM hal. 4 as expected.
  `--eval --bm25-only` reproduced BM25 0.375/0.292 and the documented
  holdout gate FAIL 0.294. `verify.sh` ALL GREEN (48 passed, 3 ignored
  live tests). Limitations F1/F4/F5 unchanged.
- 2026-12-16: **All documentation translated to English (user
  instruction).** README, AGENTS.md, PROGRESS.md, docs/00–10,
  docs/DECISIONS.md (D1–D68), and the five local skills rewritten in
  English; decimal metrics now use points (0.375) and thousands commas
  (11,893), including the canonical-value list in `scripts/verify.sh`.
  Kept verbatim by design (content, not documentation prose): the
  Indonesian golden/holdout RAG questions, program output strings
  (“Tidak ada di dokumen.”, `Sumber:`, `--- halaman N ---`), and data
  values quoted from the PDFs. Agent files already in English; the
  reviewer report language aligned to English, while explanations to
  the user stay Indonesian (AGENTS.md updated, D6 annotated).
  `verify.sh` ALL GREEN.
- 2026-12-16: **Final documentation polish (user's option (a)).**
  `README.md` rewritten from start-from-zero instructions into final-state
  documentation: the three answering layers (XBRL → abstain gate →
  two-stage context), quick start with `.env` and the corrected first-embed
  estimate (372 requests for 11,893 chunks), the full command table
  including operational flags, the measured-quality table as-is (including
  the holdout FAIL gate 0.294), code structure, and the document map
  through D1–D68. No code changes. `verify.sh` ALL GREEN.
- 2026-12-16: **Post-Phase-9 slice 3 complete (D50/D51) — roadmap
  exhausted.** D50: `Instant` timings per section in `--eval` (chunk load
  98 ms; BM25 build+golden 787 ms; reranked golden+holdout 1,019 ms;
  dense ensure+queries 5,868 ms — debug build, order-of-magnitude only).
  D51: `benches/perf.rs` + criterion `=0.8.2` (dev-dependency,
  harness=false; source modules via `#[path]`, no new lib target),
  measured optimized on 11,893 chunks: build **116 ms**, search_all
  **5.47 ms/q**, reranked **6.05 ms/q** (reference D51 comparison:
  123 ms / 3.24 / 1.86 on a different corpus). Final D52 sweep (D68):
  D38 selective OCR ✓, D39 the idx-rag name ✓, D40 sync only in ingest ✓,
  D41 SQLite+sqlite-vec ✓, D42 two-stage structure ✓ but the reranker
  rejected by measurement and the holdout gate ≥0.8 FAIL (0.294) — an
  open documented limitation, not a completion claim; D43 permission
  gate ✓; D44 documents mirror the code ✓ (dated addenda); D45
  “jumlah aset” routing ✓; D46/D47 `--dir` isolation on both paths +
  issuer filter + alias ✓; D48 threshold recalibrated to **0.3921** on
  this pipeline ✓; D49 chat model glm-5.3-flash ✓; D50/D51 (this entry) ✓;
  D52 per-figure citations, preamble, 3× chat retry (+ 3× embed retry,
  D67), `#[ignore]` live tests, non-blind set accepted as an F-series
  limitation ✓. `verify.sh` ALL GREEN including the bench target.
  Stopping here: the official roadmap (Phases 0–9 + post-Phase-9
  D38–D52) is exhausted — further decisions belong to the user.
- 2026-12-15: **Post-Phase-9 slice 2 complete (D42/D46/D47/D48), holdout
  gate FAIL recorded.** Two-stage answer context: 4 lexical + 2 dense
  (dedup, max 6); dense & abstain gate after the issuer filter (core-title
  token detection `PT …`, telekomunikasi alias). Two reranker variants
  measured degrading golden 0.375→0.125 and **rejected** — the lexical
  stage keeps BM25 top-100 order. Holdout 17 paraphrases (never used for
  tuning): reranked recall@3 **0.294 → CI gate ≥0.8 FAIL** on this
  pipeline (reference 0.824 via their chunker v9). Filtered dense:
  recall@3 0.250, MRR 0.299; D48 recalibration (0.5384 vs 0.2457) →
  threshold stays **0.3921**. Titles truncated to the `PT … Tbk` span
  (chunker v4/prefix v3; BM25 unchanged 0.375/0.292). Two live bugs
  fixed: immediate stale-prefix store reset (regression test) and
  per-batch embedding retry 3× (provider 502 at minute ±7 of a
  re-embed; passed in 12m54s). `--dir` isolation (D46) satisfied by the
  Phase 6/9 mechanisms (set+hash on both paths, fail-closed).
  `verify.sh` ALL GREEN. Stopping before slice 3.
- 2026-12-15: **Post-Phase-9 slice 1 complete (D38 + D41).** D38:
  selective OCR via `pdftoppm`+`tesseract` (5.5.0 installed on the host;
  `ind+eng` when language data is available) only for documents <10 pages
  & <10 extracted words — anything else stays an isolated Failed. Applied
  on the production sync path (`extract_pages_for_chunking`); live OCR
  smoke on a corpus letter green (`#[ignore]` test). D41: `src/store.rs`
  SQLite+sqlite-vec (vec0, cosine), signature validated on open, one-time
  migration from the legacy `vectors.json` (11,893 vectors, DB 97 MB vs
  JSON 272 MB, `.migrated` artifact discarded after identical eval),
  vec0 KNN limit 4096 clamped in `search`. Eval numbers unchanged
  (BM25 0.375/0.292; dense 0.250/0.297; XBRL 7/7). `verify.sh` ALL GREEN.
  Stopping before slice D42.
- 2026-12-15: **Phase 9 complete.** Streaming XBRL parser in `ingest.rs`
  (`zip` 2.6.1 deflate-only + `quick-xml` 0.42 — the 0.42 string-based
  API: `read_event_into`, `Cow<str>` attributes; verified on the crate
  source). Monetary facts (with `unitRef`) parsed per context:
  instant/duration periods, dimensioned flag via `<scenario>`/`<segment>`;
  concepts confirmed from real instances: `Assets`, `CurrentAssets`,
  `NonCurrentAssets` (capital C!), `ProfitLoss`, `InterestIncome`;
  entity name from DEI `EntityName`. The `index_cache/xbrl.json` cache
  uses the same hash pattern as the manifest (D37): sync isolates broken
  archives, read-only load validates hashes (fail-closed). Deterministic
  router in `rag.rs`: concept phrase (specific first) × period
  (“per 31 Maret 2025” instant; “triwulan I 2025” duration) × company
  (entity core tokens ⊆ question, telekomunikasi→telkom alias) — answers
  only on exactly one distinct value among **dimension-less** facts;
  otherwise falls through to the RAG path. Answers printed by code with
  instance+concept+period+unit citations. Live: **7/7 golden numeric
  questions exact** (Q1,Q2,Q3,Q4,Q6,Q8,Q9 as direct asks and in the
  `--eval` XBRL section: `XBRL: 7/7 eksak`), Q7 still abstains via the
  dense gate. First XBRL sync: 3 documents, 4,695 facts. New tests:
  synthetic parser + real BBCA instance, router (unique/alias/ambiguous/
  dimensioned), period parsing, XBRL cache lifecycle. `verify.sh`
  ALL GREEN. Stopping at the Phase 9 gate.
- 2026-12-15: **Phase 8 stopped at its gate (mixed extraction kept).**
  Per-page extraction selection (`read_pdf_mixed`, now the sync path;
  `CHUNKER_VERSION=3`): pages with numeric-token ratio ≥ threshold on
  plain text use plain extraction, others coordinate columns. BM25 sweep
  (re-sync per threshold): 0.15 → 0.375/0.268 (11,713 chunks); **0.12 →
  0.375/0.292** (11,893); 0.08 → 0.375/0.286 (12,129); Phase-7
  columns-only: 0.250/0.233. Adopted **0.12**. Dense at 0.12 (3,897 new
  vectors, 5m44s): recall@3 stays 0.250, MRR 0.214→**0.297**. **The 0.50
  gate is not reached** — stopped at its gate like reference D35, numeric
  work carried forward into the Phase 9 XBRL path. Mixed extraction is
  **kept** (dominant on both methods), context stays BM25, abstain
  threshold recalibrated (0.5384; 0.2457) → **0.3921**. `ensure_vectors`
  now prunes stale-id vectors from the cache (proven live:
  14,968→11,893 exactly, persisted). New tests: numeric ratio, mixed
  extraction, offline prune. `verify.sh` ALL GREEN. Stopping at the
  Phase 8 gate.
- 2026-12-15: **Phase 7 stopped at its gate (0.50 not reached).** Tested
  change: cover titles are now the company name (`PT … Tbk`, truncated
  right after “Tbk”) — `extract_title` v2 + `CHUNKER_VERSION 1→2` +
  `PREFIX_VERSION 1→2` (old vector cache invalid by D19 signature,
  rebuilt with a warning). Re-measured on the same chunks (11,071):
  BM25 recall@3 stays **0.250**, MRR 0.126→**0.233** (Q8 rank 165→11,
  Q2 359→48, Q5→1); dense recall@3 0.125→**0.250**, MRR 0.054→**0.214**
  (Q2→3, Q4→5). Both improved a lot but remain **below the 0.50 gate** —
  the phase is declared stopped at its gate like reference D33/D34, not
  quietly closed. Decision (D64): the company title is **kept** (both
  methods rose); answer context stays BM25 (highest MRR 0.233 vs 0.214 —
  the historical D34 dense-switch rationale does not apply to this
  measurement); abstain threshold recalibrated for the prefix-v2
  distribution: midpoint (weakest positive 0.5878, Q7 0.2457) = **0.4167**.
  The 1200→500 chunk dimension is not repeated (our chunker has been
  500 since Phase 2). New flags: `ingest --no-embed` (sync only) and
  `ask --eval --bm25-only`. Full re-embed 11m52s. `verify.sh`
  ALL GREEN. Stopping at the Phase 7 gate.
- 2026-12-15: **Phase 6 complete.** Manifest `index_cache/chunks.json`
  (D31): per document `doc_id` (corpus-root-relative path, recursive),
  FNV-1a content hash, `chunker_version=1`, `error: Option` marking an
  isolated Failed, and stored chunks (`Chunk` is now serde). `ingest`
  now **syncs first** — new/changed (hash/version mismatch) are
  reprocessed, unchanged reused, deleted dropped, corrupt becomes Failed
  without failing the corpus — then embeds whatever lacks a vector.
  `ask`/`--retrieve-only`/`--eval` are read-only (D40): chunks load from
  the manifest, the indexed set must equal the PDFs in `--dir` and
  hashes must match; mismatch ⇒ fail-closed “run ingest first” (full
  two-path isolation is post-Phase-9 D46/D47). Live smoke: first sync
  8 new/11,071 chunks (49 s), second sync **8 reused in 6 s, 0 new
  vectors**; `--eval` from the manifest identical numbers (BM25 0.250,
  dense 0.125, threshold 0.3759) in 10 s; empty `--dir` rejected.
  Lifecycle sync tests (add/reuse/corrupt-isolated/delete) green. On the
  roadmap's chunker-quality gate: that era's figure (≥0.90) was measured
  on the pre-D32 corpus; on today's IDX corpus BM25 stays 0.250 — that is
  Phase 7 territory, not a sync defect. `verify.sh` ALL GREEN. Stopping
  at the Phase 6 gate.
- 2026-12-15: **Phase 5 complete as an audit (re-execution).** Fresh
  experiment on today's IDX corpus (pre-D32-era numbers in `docs/08` not
  used): scratch outside the repo with `rig-fastembed =0.47.2` embedding
  the same 11,071 chunks (exported via the new `ingest --dump-chunks-json`
  flag) with local MultilingualE5Small 384d — **recall@3 0.000 / MRR
  0.007** vs remote NVIDIA 0.125/0.054 and BM25 0.250/0.126; full embed
  264 s (42 texts/s) vs 12m22s limiter-timed remote, local cosine scores
  compressed to 0.89–0.93. A 465 MB model download into `./.fastembed_cache/`
  (discarded) + ONNX binaries at build time. `rig-candle 0.47.2`
  re-verified from fetched source: a generation/completion API, not
  embedding. Decision (D63, addendum `docs/08` section 5): local is not
  a project dependency at all until an offline need appears; the
  fine-tuning gate D25 stays untriggered (numeric/exact failures, not
  language mismatch; golden barred from training); web deployment stays
  deferred (D26 conditions unmet). Only production-code change: the
  `--dump-chunks-json` export flag. Stopping at the Phase 5 gate.
- 2026-12-15: **Phase 4 complete.** Full `ask`: embed query → best dense
  score < **0.3759** (Phase 3 calibration) ⇒ `Tidak ada di dokumen.`
  without calling chat; otherwise context = top-4 BM25 chunks (D28),
  numbered provenance prompt + context-only/anti-number-speculation
  preamble. Rig agent verified by `rig-scout` (facade feature `agent`
  added, `AgentBuilder::new(client.chat(model)).preamble(…).build()`
  synchronous, `agent.prompt(…).await.output()`, `.chat()` not
  `.completion()` per D10; D62). Chat retry max. 3× linear backoff
  2s/4s (D52). Deterministic citations printed by code from metadata
  (D14), narrowed to chunks containing figures quoted in the answer
  (≥6 digits) with all-context fallback never zero (D52); when the model
  itself abstains, no `Sumber:` list is printed. Live smoke: negative Q7
  ⇒ gate abstention in 51 s with no LLM; positive Q5 ⇒ answer +
  `Sumber:` (TLKM hal. 98/2/4). Operational note: the NVIDIA chat
  endpoint returned consecutive 504s (3 attempts ≈16 min failed, next
  attempt succeeded; live chat test 553 s) — the existing retry is the
  official mitigation, not a code-path defect. Specific numeric
  questions (Q1–Q4) stay weak in Phase 4 — the XBRL path is Phase 9,
  per the roadmap. `verify.sh` ALL GREEN. Stopping at the Phase 4 gate.
- 2026-12-15: **Phase 3 complete.** Live dense with the user's
  `NVIDIA_API_KEY` (`.env` mode 600) after two evidence-rooted fixes
  (D61): (1) Rig facade feature `rustls` added — without a TLS stack
  `rig-reqwest` runs feature-less and all HTTPS fails at send time
  (evidence: curl 200 vs empty `cargo tree` features); (2)
  `InjectInputType` middleware (`HttpMiddleware::before_request_body`,
  verified by `rig-scout`): injects `input_type` into `/embeddings`
  JSON bodies, separate `passage` (documents) and `query` (`embed_text`)
  instances. One-text live test passed (dim 2048, D9) before the full
  corpus embed: **11,071 new vectors in 12m22s** (346 batches × 2 s
  limiter, D24), cache `index_cache/vectors.json` signed
  `nvidia/nemotron-3.5-embed-1b|1|2048` (285 MB JSON — the cost of a text
  format; the binary SQLite store is D41). Comparison table in
  `ask --eval`: **BM25 recall@3 0.250 / MRR 0.126** vs **dense recall@3
  0.125 / MRR 0.054** — raw dense is weaker (aligned with the historical
  D42 canonical figure), so hybrid is **not** taken at this gate; the
  Phase 4 context candidate = BM25 with a dense abstain gate. Measured
  abstain calibration: weakest positive **0.5039** (best post-ranking
  dense score per positive question) vs negative Q7 **0.2479** →
  **threshold 0.3759** (this figure was hardcoded at the start of
  Phase 4; the historical D48 recalibration produced 0.37 on the final
  pipeline). `ask --retrieve-only` prints top-5 dense + score +
  `file hal. N` + section. 26 tests passed + 1 previously-green-manual
  ignored live test, `verify.sh` ALL GREEN (including fixing a bug in
  the script itself: the 644-file check now excludes `.env`, which must
  be 600). Stopping at the Phase 3 gate.
- 2026-12-15: **Phase 3 in progress (not complete).** (1) BM25 baseline
  first (roadmap step 5): `src/retrieval.rs` tokenizer D23/D42 (Unicode
  lowercase, maximal alphanumeric tokens, `.`/`,` thousand separators
  between digits stay inside the token, no stopwords/stemming) + Okapi
  BM25 k1=1.2/b=0.75 over `embedded_text()` with section-token boost ×3
  total; `src/eval.rs` golden 9 questions from `docs/05` + hit = matching
  file & needle in normalized embedded text. Measured on 11,071 chunks:
  **recall@3 0.250, MRR 0.126** (Q5 rank 3, Q6 rank 2, Q9 rank 6;
  Q1 1226, Q2 359, Q3 1434, Q4 5966, Q8 165 — numeric questions are
  indeed weak in BM25, consistent with `docs/02` pitfall #2). (2) Dense
  path in `src/rag.rs` from APIs verified by `rig-scout` on the pinned
  source (re-checked manually): client
  `OpenAIConfig::new(key).with_base_url(...).client().embedding(model, None)`
  + `EmbeddingsBuilder::documents(...).build().await`, queries via
  `model.embed_text(...)`, returns `Vec<f64>` per text, no facade feature
  beyond the already-active `reqwest`; `tokio` added for the runtime.
  Hand-made embedding batches of 32/request + 2-second inter-request
  limiter (D24); `index_cache/vectors.json` cache validated by signature
  `{model}|{prefix_version=1}|{dim}` (D19) — stale/mismatched rebuilt
  with a warning; exact brute-force cosine; abstain calibration =
  midpoint (weakest positive, negative Q7). `ingest` now embeds the
  corpus (manifest stays Phase 6), `ask --retrieve-only` prints top-5
  dense + score + sources, `ask --eval` adds the dense table +
  calibration when a key exists. **Live blocker:** `NVIDIA_API_KEY` was
  absent on the host (env and `.env`) and the backup archive held no
  vectors — dense measurement + threshold numbers could not yet be
  produced; live tests marked `#[ignore]` (2048 dimensions per D9).
  No-key behavior verified: `--eval` still prints BM25 then
  `dense: pending — …`, `--retrieve-only` fails with a clear context
  message. 24 tests passed + 1 ignored, `verify.sh` ALL GREEN.
  **Continuing Phase 3 needed:** the user puts `NVIDIA_API_KEY` in
  `.env` (mode 600) or the environment; first corpus embed ±346 requests
  × 2 s limiter ≈ 12 minutes (D24) — run `cargo run -- ingest` once,
  then `ask --eval` for the full table + calibration.
- 2026-12-15: **Phase 2 complete.** Generic chunker in `src/ingest.rs`:
  `Chunk{chunk_id, doc_id, title, file, page, section, text}` per the
  `docs/01` contract; line packing ≤500 chars (`MAX_CHARS`, D33) with
  flushes at detected headings (≥70% uppercase letters, ≤80 chars, no
  sentence-final punctuation — the heading becomes the running
  `section`) and at page ends; lines >500 chars split per 500 chars;
  letter-tracked heading lines rejoined first (`join_spaced_letters`,
  `docs/02` pitfall #1); sliding-window fallback 500/overlap-100 when a
  page's structure yields no chunks. Cover title: preference for a
  “Laporan Keuangan” line on page 1 (cover letters often start with a
  document number), then the first long line, then the file name.
  `chunk_id` FNV-1a over `(doc_id, page, section, occurrence index, text)`,
  16 hex chars (D19) — explicit, not `DefaultHasher`.
  `Chunk::embedded_text()` = prefix `[doc_id | title | section|-] text`
  (`docs/01` contract, D4). CLI: `ingest --dump-chunks` prints a
  per-document summary + first-chunk sample (id, page, file, embedded-text
  head) — measured total **11,071 chunks** from 8 documents (early
  chunker version; the reference ±9,853 figure is the later D31
  chunker's, re-measured in Phase 6). Tests (14 passed): golden facts
  Q1–Q4/Q6/Q8/Q9 land in chunks with correct `doc_id`/`file`/`page` vs
  their column-extraction pages; the whole corpus chunks to ≤500 chars
  with unique & stable `chunk_id`s; heading/packing/section/fallback/
  title units. `verify.sh` ALL GREEN. Stopping at the Phase 2 gate.
- 2026-12-15: **Phase 1 complete.** Two-crate benchmark on 3 corpus files
  vs the `pdftotext -layout` oracle (scratch outside the repo, discarded;
  `lopdf` does not enter the project's `Cargo.toml`): pdf-extract word
  recall 0.999–1.000 with needles found in 3/3 files vs lopdf
  0.936–0.941 and **0 words on GOTO** — confirming
  `pdf-extract =0.12.1` (D8/D20, reconfirmed in D60). `src/ingest.rs`:
  `PageText{page,text}`; `read_pdf` (plain per page via
  `extract_text_by_pages`) and `read_pdf_columns` (custom `OutputDev`:
  glyph+coordinates → widest empty gutter mid-page → left column then
  right; separate pure renderer). `ingest --dump <PATH> [--columns]`
  prints `--- halaman N ---` per page. New dependencies: `anyhow`,
  `pdf-extract`, type-only `euclid` (D60). `clippy.toml` gained
  `allow-expect-in-tests` (D15: in-test allowance covers unwrap+expect).
  Tests (6 passed): all 8 corpus PDFs read without panicking, sequential
  1-based page numbers (smoke: BBCA_FinancialStatement 72 pages =
  `pdfinfo`), the 7 golden facts Q1–Q4/Q6/Q8/Q9 (`docs/05-eval.md`)
  present in whitespace-normalized extracted text (D17/D21), synthetic
  column renderer not interleaved, column extraction of a corpus sample
  >1000 words. Per-page selection for table pages (D35) is Phase 8 work —
  both extraction modes are now available as its prerequisite.
  `verify.sh` ALL GREEN. Stopping at the Phase 1 gate.
- 2026-12-15: **Phase 0 complete.** `cargo init` (`idx-rag`);
  `rig = "=0.47.2"` with `default-features = false` + minimal feature
  `reqwest` (chosen by `rig-scout` from the pinned source: the only
  feature unlocking the `OpenAI::new`/`client()` constructors without
  dragging in the `cli` coding-agent binary, D15 — the TLS stack was
  deferred to the phase that actually sends HTTPS); `clap` derive for
  empty `ingest`/`ask` subcommands; `serde_json/float_roundtrip` (D15);
  lints `unwrap_used`/`expect_used = deny` + `clippy.toml:
  allow-unwrap-in-tests`; one Rig pattern from a pinned doc-test
  (`OpenAI::new("key").embedding(...)`,
  `rig-core-0.47.2/.../wire/modality.rs`) compiled & passing as an
  offline unit test with no network; `scripts/verify.sh` (permissions
  D43 → fmt → clippy → test → build → canonical numbers → corpus) and
  `scripts/check_corpus.sh` (D18) created; tree permissions aligned to
  D43 (dirs 755, files 644, `scripts/*.sh` 755). The default corpus +
  `rust-toolchain.toml` (1.99.0) were restored **data-only** from the
  host backup archive `/data/home/idx-rag-code-data.tar.gz` — no code
  from that archive was used. `verify.sh` ALL GREEN, `ingest`/`ask`
  smoke tests print the Phase 0 stub. Stopping at the Phase 0 gate.
- 2026-12-15: `PROGRESS.md` reset reaffirmed as the start-from-zero
  point before the execution roadmap was shown; no phase marked done
  in this checkout.
- Reorganization: roadmap `09` merged into `04`; `docs/` renumbered
  gap-free (06–10); `AGENTS.md`/`PROGRESS.md`/`README.md` created new
  as the start-from-zero point. Decisions: D55/D56 in `docs/DECISIONS.md`.
- Agents & skills rebuilt lean (3 agents, 4 commands, 5 single-file
  skills). Decision: D57 in `docs/DECISIONS.md`.
- The Superpowers plugin is declared in `opencode.json` (stays a plugin,
  not local skills); verified with `opencode plugin check`. Decision: D58.
- The Superpowers plugin is locked to the exact D58-verified commit in
  `opencode.json`. Decision: D59 in `docs/DECISIONS.md`.
- Two full rounds of documentation & agent-file consistency audit
  (S1–S9, B1–B3, R1–R7, T1–T4): `DECISIONS.md` ranges & categorization,
  the `benches/perf.rs` exception (D51), the two-layer status banner,
  `docs/06`–`10` title numbering, F-series definitions, SOP delegation
  to the `satu-fase` skill, the “Canonical numbers now” table +
  precedence rule + reviewer checks, link trimming in `docs/09`, era
  labels & the 2026-12-15 host re-measurement in `docs/07`–`08`, the
  root `.gitignore`, and reference-status markers at the heads of
  `docs/00`, `01`, `03`, `06`.
