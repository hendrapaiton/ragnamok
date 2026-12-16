---
name: jaga-sederhana
description: Keep code small and readable — the smallest change that fully completes the task, no premature abstraction. Use when writing/trimming code, choosing dependencies, or when the user says "ponytail", "be lazy", "yagni", or complains about over-engineering.
---

# Keep it simple

The canonical rules live in Hard Rule 3 of `AGENTS.md` (allowed source
files — including the `benches/perf.rs` D51 exception — and the
`DECISIONS.md` entry for new dependencies) and the anti-abstraction rule
in `docs/00-overview.md` (a new trait/abstraction only with two real
implementations). This skill adds two application heuristics:

- The smallest change that actually completes the task; an answer a busy
  human grasps in one read. Separate pure functions so they are easy to
  test without a model/API (module principle in `docs/01-architecture.md`).
- When a far shorter path exists (delete code, use std, use features
  already in Rig), take it and say why in one sentence.
