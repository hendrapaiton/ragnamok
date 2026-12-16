# 03. Working with Rig safely

Rig is a Rust library for LLM applications. Main repo:
`0xPlaygrounds/rig`. Documentation: docs.rig.rs.

## Warnings
Rig's API changes fast between versions (module paths, builders, client
patterns). Articles, blogs, and model memory go stale quickly — never
write Rig API from memory.

## Mandatory procedure
1. Pick one stable version, **pin it exactly** in `Cargo.toml`
   (`rig = "=0.47.2"`, D7), and record it in `DECISIONS.md`.
2. `cargo fetch`, then read the real source in
   `~/.cargo/registry/src/*/rig-core-0.47.2/` (and neighboring crates:
   `rig`, `rig-agent`, etc.) — especially its doc-tests (compiled and
   tested, the safest source).
   Note: the `examples/` folder is **not** shipped in the crates.io
   package (the `include` field is only `/src/**`, verified for 0.47.2).
   For end-to-end examples, clone the Rig repo and check out the
   matching release.
3. Copy **patterns** from doc-tests/`examples/` of the same version.
4. If no example exists for your need, record the finding and ask the
   user before guessing. The `rig-scout` subagent exists for this work.

## Rig concepts this project uses (verify on the pinned version)
- Embedding models are created from a provider client; `EmbeddingsBuilder`
  computes embeddings for document sets.
- `Agent` + `.chat()` (not `.completion()`): answers from code-supplied
  context (D10/D42). `dynamic_context` is not used in the production path.
- Vector store: since D41 production uses its own SQLite + sqlite-vec
  store (`src/store.rs`) behind the same interface; `InMemoryVectorStore`
  is historical (Phases 3–4).
- Documents being embedded satisfy the `Embed` contract on the pinned version.

## Crate structure at 0.47.2 (verified)
The `rig` facade re-exports `rig_core`; there are also `rig-agent`,
`rig-candle`, `rig-fastembed`. The `rig` default features are heavy
(`agent, derive, reqwest, rustls, cli` — `cli` builds the `rig`
coding-agent binary), so the project uses
**`default-features = false`** + only the needed features (D15).

## Provider
- NVIDIA API (OpenAI-compatible) through Rig's OpenAI provider: client
  from `OpenAIConfig` with base URL `https://integrate.api.nvidia.com/v1`,
  key from the `NVIDIA_API_KEY` environment variable. For compatible
  endpoints use `.chat(model)`, not `.completion(model)` (the default
  `/responses` route is unsupported).
- Embedding: `nvidia/nemotron-3.5-embed-1b`, 2048 dimensions (D9). The
  model is asymmetric and requires `input_type` (`passage`/`query`),
  which Rig's OpenAI dialect does not send — solved with the local
  `InjectInputType` middleware transport in `rag.rs`; an upstream issue
  draft was prepared separately (the file is not kept in this repo).
- Chat: `z-ai/glm-5.3-flash` (D49; the previous model is DEGRADED). The
  model name can be overridden via `NVIDIA_CHAT_MODEL`.
- Budget: provider hard limit 40 RPM, operational **30 RPM** through a
  single 2-second rate limiter; corpus embedding in slices of 32
  texts/request (D24).
- Local alternative still supported by Rig: Ollama — used again if the
  data policy changes (D3).

## Good habits
- Print chunk counts, vector dimensions, and similarity scores when
  debugging.
- Never call paid APIs from automated tests. Model-needing tests are
  marked `#[ignore]` and run manually, in proportion.
