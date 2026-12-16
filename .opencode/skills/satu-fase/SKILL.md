---
name: satu-fase
description: Work one roadmap phase per session. Use for every implementation task in this repo — start by reading PROGRESS/roadmap, do one item, run the verify gate, then stop and ask the user before the next phase.
---

# One phase per session

The single operational SOP for implementation work in this repo. The
normative rules live in Hard Rules in `AGENTS.md` — this skill does not
repeat them, only their per-session order of application:

1. Read `PROGRESS.md` and `docs/04-roadmap.md` (Hard Rule 1); determine
   the running phase and the next unfinished item — do only that.
2. Do the smallest item that completes the task (Hard Rule 3). If it
   touches Rig, verify the API first (Hard Rule 2); if it adds a
   dependency, record its decision entry (Hard Rule 3).
3. Close the session per the existing rules: verify gate (Hard Rule 4),
   explanation in Indonesian (Hard Rule 7), and updates to
   `PROGRESS.md` / `docs/DECISIONS.md` (Hard Rule 9).
4. Stop. The next phase needs the user's explicit OK (Hard Rule 1).
