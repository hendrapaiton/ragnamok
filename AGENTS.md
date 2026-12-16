# Ragnamok: agent instructions

## Mission
Build a small, focused RAG command-line tool in Rust on top of the **Rig**
framework: `ragnamok`. It answers questions about any directory of
text-bearing PDFs (default corpus since D32: a sample of Indonesian IDX
financial statements in `data/IDX_Financial_Statements/`; selectable via
`--dir`), always citing its source (document, page).
`ingest` syncs the index from a manifest (`index_cache/chunks.json`):
new/changed PDFs are processed, deleted ones dropped, corrupt ones isolated
as failures. `ask` never syncs (D40) — it only reads the index built by
`ingest`. Mapped numeric questions are answered deterministically from XBRL
instances in the corpus, without an LLM (D37).

## Who you are working with
A learner who wants to become a contributor to Rig later. So:
- Work in **small steps** and **teach**. Explain in **Indonesian**.
- Code, comments, identifiers, and commit messages are in **English**.
  Documentation is in **English** too (since 2026-12-16 by user instruction;
  Indonesian remains for explanations to the user and for RAG content such
  as golden questions).
- Prefer simple and readable over clever. No premature abstraction.

## Start from zero (first session in a fresh checkout)
1. Read this file, then `PROGRESS.md`, then `docs/04-roadmap.md`.
2. Confirm prerequisites: `rustc`/`cargo` (toolchain pinned by
   `rust-toolchain.toml`), `poppler-utils` (`pdftotext`, `pdffonts`),
   `git init` done so `Cargo.lock` can be committed from day one.
3. Confirm the corpus gate: `scripts/check_corpus.sh` (8 IDX PDFs with a
   text layer; other corpora via `--dir`).
4. Work **Phase 0 only** (see roadmap): `cargo init` in this folder (no new
   subfolder), pin `rig = "=0.47.2"` with `default-features = false`,
   `cargo fetch`, verify the real Rig API via the `rig-scout` subagent —
   never from memory (see `docs/03-rig-notes.md`).
5. `main.rs` gets empty `ingest`/`ask` subcommands; record D7 in
   `docs/DECISIONS.md`; run `scripts/verify.sh` until green; stop and ask
   the user before Phase 1.

## Hard rules
1. **One phase at a time.** Read `PROGRESS.md` and `docs/04-roadmap.md`
   first. Never start the next phase without the user's explicit OK.
2. **Never invent Rig API.** Pin one exact version in `Cargo.toml`, run
   `cargo fetch`, then read the real source in
   `~/.cargo/registry/src/*/rig-core-<version>/` (including doc-tests,
   which compile). The crates.io package has no `examples/` — for those,
   clone the Rig repo at the matching release. Use `rig-scout`; if you
   cannot verify an API, say so instead of guessing.
3. **Keep it small.** Source files are only `src/main.rs`, `src/ingest.rs`,
   `src/rag.rs`, `src/store.rs` (D41), `src/retrieval.rs`, `src/eval.rs`
   unless the roadmap says otherwise. The sole standing exception is
   `benches/perf.rs`, the local benchmark harness recorded in D51 (with
   `criterion` as its dev-dependency); any further bench/example file needs
   its own `docs/DECISIONS.md` entry first. Every new dependency needs an
   entry in `docs/DECISIONS.md` (what, why, alternative considered).
4. **Gate:** run `scripts/verify.sh` before saying a task is done. If you
   cannot run it (toolchain missing, no permission), say so plainly. Never
   claim it passes without running it.
5. Corpus directories under `data/` are read-only for agents. Never commit
   `index_cache/`, `models/`, or secrets.
6. No `unwrap()`/`expect()` outside tests (enforced by clippy lints, D15).
   Use `anyhow::Result` and add context to errors.
7. After each change, give a short Indonesian explanation: what changed,
   why, and **one** Rust concept it demonstrates.
8. Commits follow Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`,
   `refactor:`), the same convention Rig uses.
9. At the end of every session, update `PROGRESS.md` and, if a choice was
   made, `docs/DECISIONS.md`.

## Stack (decided, see docs/DECISIONS.md)
Rust, `rig` pinned `=0.47.2` (`default-features = false`), `tokio`, `clap`,
`anyhow`, `serde`/`serde_json`, `pdf-extract` (D8). Phases 3–4 use the
NVIDIA API (OpenAI-compatible) through Rig's OpenAI provider, key from the
environment (D3); operational budget 30 RPM of a hard 40 (D24, docs/06).
XBRL numeric path uses `zip` + `quick-xml` (D37). Vectors live in SQLite +
sqlite-vec (`index_cache/vectors.db`, D41); answering context uses
two-stage retrieval — reranked lexical top-4 plus dense fill to 6
passages (D42). Chat model `z-ai/glm-5.3-flash` (D49), abstain threshold
0.37 (D48).

## Commands
- `scripts/verify.sh`  : permissions gate (D43), fmt check, clippy (deny warnings), tests, build, corpus
- `scripts/check_corpus.sh` : confirms the 8 IDX-sample PDFs exist and have a text layer
- `cargo run -- ingest` (syncs + embeds) / `cargo run -- ask "<question>"` (reads the index only, D40)
- `cargo run -- --dir <other-corpus> ask "<question>"`  (any PDF directory as corpus)

## Agent support files
- `opencode.json` (project root) — Superpowers stays an OpenCode plugin
  (`plugins: ["superpowers@git+https://github.com/obra/superpowers.git#522986dabe61efd8bee711a6ffe30df679cf6195"]`),
  pinned to the exact commit verified in D58 (D59), not local skills;
  verified with `opencode plugin check`.
- `.gitignore` (project root) — never commit `target/`, `index_cache/`,
  `models/`, or `.env` (D18)
- `.opencode/agents/rig-scout.md` — finds the real Rig API in the pinned source
- `.opencode/agents/reviewer.md` — reviews a diff against these rules (read-only)
- `.opencode/agents/tutor.md` — explains a Rust/RAG concept using this repo's code
- `.opencode/commands/next.md` — continue the current phase, then stop
- `.opencode/commands/phase-done.md` — check acceptance criteria + update PROGRESS/DECISIONS
- `.opencode/commands/verify.md` / `explain.md` — run the gate / explain the last change
- `.opencode/skills/` — one SKILL.md each: `satu-fase` (one phase per
  session + verify gate), `verifikasi-rig` (pinned-version API checks),
  `jaga-sederhana` (smallest correct change), `tanya-kritis` (stress-test
  a plan), `keamanan-lokal` (local security review)

## Read on demand (docs/, numbered in reading order)
- `docs/00-overview.md`  goal, scope, non-goals
- `docs/01-architecture.md`  data flow and module contracts
- `docs/02-corpus.md`  what the PDFs look like and the extraction pitfalls
- `docs/03-rig-notes.md`  how to work with Rig safely
- `docs/04-roadmap.md`  the single roadmap: phases, acceptance criteria, execution order
- `docs/05-eval.md`  golden questions used to judge retrieval
- `docs/06-nvidia-models-rpm.md`  NVIDIA model shortlist and the 40 RPM budget
- `docs/07-host-resources.md`  measured resources of this host and per-phase feasibility (dated snapshot, remeasured 2026-12-15; remeasure again before any new infrastructure decision)
- `docs/08-fase5-audit.md`  phase 5 stretch audit: local embedder, fine-tuning gate, deploy (historical archive on the pre-D32 corpus; D29 justification only)
- `docs/09-study-notes.md`  study notes (linking summary, not a source of truth): run cheat sheet, pointers to canonical docs, Rust lessons
- `docs/10-xbrl-spike.md`  XBRL spike evidence (D36) behind the phase 9 numeric path (D37)
- `docs/DECISIONS.md`  decision log D1–D70 (what, why, alternative)
