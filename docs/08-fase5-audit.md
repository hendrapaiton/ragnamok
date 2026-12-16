# 08. Phase 5 audit (stretch): local embedder, fine-tuning, deploy

Status: audit complete; adoption only as needed (optional local path).
An upstream Rig issue submission and any deployment need the user's
external accounts and are not done from here.

> **Era label for every experiment number in this document:** the
> measurements in section 1 were taken on **the project's early corpus
> (15 pre-D32 documents)**, not today's IDX corpus — that early corpus
> was permanently deleted in D32 (see `docs/02-corpus.md`). Current
> numbers live in the "Canonical numbers now" section of
> `docs/DECISIONS.md`; never mix the two eras.
> **Remaining practical relevance: historical justification for D29
> only.** Re-measurement is impossible — the early corpus was
> permanently deleted (D32) and is not in this checkout — so the numbers
> in this document will not be updated and must not ground a new
> local-embedder decision without a fresh experiment on today's corpus.

## 1. Rig's built-in local embedder (0.47.2, verified via crates.io + source)
- `rig-candle` 0.47.2 is local **completion** (Llama, SmolLM2, Qwen3),
  **not embedding** — the “embedding with candle” assumption fails for
  this version.
- `rig-fastembed` 0.47.2 is a fastembed-rs (ONNX) integration; the model
  downloads from Hugging Face on first use, the ONNX runtime at build time.

Measured experiment on the project's early corpus — 15 pre-D32 documents
later permanently deleted (D32), with that era's question set — through
the optional `local-embed` feature (default **off**):

| Method | recall@3 | MRR |
|---|---|---|
| NVIDIA nemotron-embed-1b (remote) | 0.706 | 0.641 |
| Local MultilingualE5Small via rig-fastembed (384d) | **0.912** | **0.834** |
| BM25 (baseline) | **1.000** | 0.971 |

Never compare these directly with today's IDX-corpus numbers (raw BM25
0.375; raw dense 0.125 — `docs/DECISIONS.md`, "Canonical numbers now",
D42): different corpus and question set era.

Dense failures (local and remote alike) concentrate on exact-code
questions — the same semantic weakness, not a domain-language mismatch.

Decision (D29): the local path stays as an **offline option**
(feature-gated, does not change the default build, is not the abstain
gate — the local gate margin is too thin compared with NVIDIA cosines).

## 2. Fine-tuning: the D25 gate did not trigger
Error analysis shows dense failures are exact-code (lexical) questions,
not corpus domain-language mismatch. There is no evidence of the
language mismatch D25 requires — the fine-tuning experiment **was not
run**. The golden set must never enter training data under any condition.

## 3. Alternative vector stores (executed in D41)
The store comparison behind the same interface ended with SQLite +
sqlite-vec (`src/store.rs`): one file, no server, enough for ±10k
chunks. Rejected measured alternatives: external servers (a separate
process) and heavier stores.

## 4. Deployment
Post-MVP only, and only when D26's conditions hold: a pre-embedded
index artifact, a private corpus outside git, quota protection for the
40 RPM limit at a public endpoint. The same CLI core is the basis; the
development host (`docs/07-host-resources.md`) is not a serving place.

## 5. Re-run audit addendum (2026-12-15, today's IDX corpus)

A fresh experiment on the running IDX corpus (11,071 chunks, exactly
the same ones as the NVIDIA path; scratch outside the repo,
`rig-fastembed =0.47.2` directly, local `MultilingualE5Small` 384d, raw
embedded texts without E5 `query:`/`passage:` prefixes — a recorded
limitation):

| Method | recall@3 | MRR | Time to embed 11,071 chunks |
|---|---|---|---|
| BM25 (Phase 3) | 0.250 | 0.126 | — (instant, local) |
| NVIDIA nemotron (remote) | 0.125 | 0.054 | 12m22s (limiter-dominated, D24) |
| Local MultilingualE5Small | **0.000** | **0.007** | 264 s (42 texts/s, CPU) |

Supporting findings:

- `rig-candle` 0.47.2 re-verified from source: its exports are a
  generation/completion API (`GenerationConfig`,
  `CandleCompletionResponse`); there is no embedding API — section 1's
  claim still holds.
- Local cosine scores are compressed (best per question 0.89–0.93,
  negatives included) — the local abstain-gate margin is indeed thin as
  D29 noted, and on this numeric IDX corpus its quality is far below
  the remote path.
- Local adoption burden: a 465 MB model download (into
  `.fastembed_cache/` in the working directory by default — the
  experiment artifact was discarded) plus ONNX Runtime binary downloads
  at build time (`ort-download-binaries`).

Re-run verdict (D63): the local embedder does **not** become the
production path or a project dependency at all (stricter than D29's
feature-gated-off) — it reopens only if an offline requirement appears,
with a fresh experiment and calibration. The D25 fine-tuning gate stays
untriggered: Phase 3–4 retrieval failures concentrate on numeric/
exact-token questions (BM25 is weak there too), not domain-language
mismatch; the golden set stays out of training. Web deployment stays
post-MVP: D26's conditions are unmet (the sample corpus is committed in
this repo, no shared pre-embedded index artifact exists, no public
endpoint quota protection).
