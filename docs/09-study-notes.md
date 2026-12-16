# 09. Study notes: the whole Ragnamok journey

A summary document for re-reading — **not a source of truth**. Details
and canonical versions of everything live in the source documents
(linked below); if this summary and a source document disagree, the
source document wins. The system behavior described in `docs/00`–`docs/10`
is the reference status of the project's final state; the current
position in this checkout is determined by `PROGRESS.md`.

## Run cheat sheet
```
scripts/verify.sh                                   # gate: permissions, fmt, clippy, test, build, corpus
cargo run -- ingest                                 # sync + embed the default corpus
cargo run -- --dir <other-corpus> ingest            # another corpus
cargo run -- ask "<question>"                       # reads the index only (D40), no sync
cargo run -- ask --retrieve-only "<question>"       # inspect retrieval without the LLM
cargo run -- ask --eval                             # golden+holdout metrics per method
cargo run -- ingest --dump / --dump-chunks          # inspect extraction/chunking
```
Model keys are read from the environment / `NVIDIA_API_KEY`; the XBRL
numeric path needs no API key at all.

## Read it at the source (not duplicated here)

- Module map, data contracts, architecture principles: `docs/01-architecture.md`
- Per-phase criteria and reference status: `docs/04-roadmap.md`
  (current execution position: `PROGRESS.md`)
- Canonical current numbers: the **"Canonical numbers now"** section in
  `docs/DECISIONS.md`
- Decisions by topic: the sections in `docs/DECISIONS.md`
  (Foundations, Data & corpus, Retrieval & answering, XBRL numeric path,
  Phase 5 (stretch), Repository & documentation governance)
- Open limitations: the F-series section in `docs/DECISIONS.md` and
  "Current and open status" in `docs/04-roadmap.md`

## Rust lessons from this project
- **Ownership/borrowing**: `Chunk` is plain synchronous data in
  `ingest.rs`; only `rag.rs`/`main.rs` are async — module boundaries
  follow ownership of the work, not just files.
- **Traits**: the store/vector interface swapped implementations
  (memory → SQLite) without changing callers — a trait earns its place
  when there are two real implementations.
- **Error handling**: `anyhow::Result` + `.with_context(...)` on every
  production path; `unwrap`/`expect` are lint-denied outside tests (D15).
- **Pure functions**: tokenization, chunking, and reranking are
  model-free functions → fast unit tests with no API key.
