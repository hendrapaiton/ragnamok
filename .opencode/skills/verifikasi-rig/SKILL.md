---
name: verifikasi-rig
description: The safe way to use Rig in this repo — exact version pin, cargo fetch, read registry source and doc-tests, copy patterns, never write API from memory. Use before writing any code that calls Rig.
---

# Rig API verification (D7)

The canonical procedure lives in Hard Rule 2 of `AGENTS.md` and in
detail in `docs/03-rig-notes.md`; searching the pinned-version API is
delegated to the `rig-scout` subagent (procedure in
`.opencode/agents/rig-scout.md`). This skill is only the marker for
that step: **before writing any code that calls Rig, verify first
through that path** — never write API from memory, blogs, or another
version. If the needed pattern is not found, record the finding and
ask the user (Hard Rule 2); do not invent module/trait/builder names.
