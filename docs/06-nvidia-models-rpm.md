# 06. NVIDIA model selection + RPM budget

Provider limits (free-tier NVIDIA NIM): **40 requests/minute (RPM)**,
confirmed from live responses. This budget governs the design of every
provider path.

## Principle: RPM counts requests, not texts
One embedding request can carry many texts (the input is an array), so
compliance is mainly about the **number of calls**, not corpus size.
One `ask` = 1 query embedding + 1 chat; evaluation embeds one query per
question, the corpus is read from cache/vector DB.

## Operational rules (D24)
1. **Target 30 RPM** (75% of the hard limit) through a single rate
   limiter (2 seconds) in `rag.rs`, on every path (corpus embedding,
   query, chat).
2. **Hand-made batching: 32 texts/request**, sequential slices. Never
   one builder call for the whole corpus — Rig would send one huge
   batch and hit the limit.
3. HTTP 429s are retried with backoff that still passes through the
   limiter; chat also retries up to 3× (D52).
4. **The cache is the main saver:** only new/changed chunks are
   re-embedded (manifest D31 + vector signature D19/D41).

## Selected models (measured, not guessed)
| Role | Model | Notes |
|---|---|---|
| Embedding | `nvidia/nemotron-3.5-embed-1b` (D9) | 2048 dimensions verified live; the only shortlist candidate callable on this account (others 410/404). Asymmetric: `input_type` is mandatory via a local wrapper. |
| Chat | `z-ai/glm-5.3-flash` (D49) | Replaced the DEGRADED `nemotron-3.5-bolt-e4b` (D10); chosen from live tests of callable candidates on the same account. Overridable via `NVIDIA_CHAT_MODEL`. |

The 8B variant was rejected early on: it saves no RPM (still 1 request)
and is slower. English-only models are not used — Indonesian-language
retrieval needs a multilingual model.

## Fine-tuning (D25)
Experiments only, post-MVP, and only if the baseline shows a domain
language mismatch (not merely “chunking/retrieval problems”). The
golden set must never enter training data. The gate has not triggered
on the running corpus (see `docs/08-fase5-audit.md`).
