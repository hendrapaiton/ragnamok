---
description: Check the current phase against its acceptance criteria, then update progress.
---

Load the `satu-fase` skill and follow its session flow. On top of it,
the phase-done additions are:
1. Re-read the acceptance criteria of the current phase in `docs/04-roadmap.md` and check the work against them.
2. Ask the `reviewer` subagent to check the diff for this phase.
3. Close out per `satu-fase` (honest `scripts/verify.sh` result, Indonesian summary, stop for the user's explicit OK), additionally checking the phase box and adding a session-log entry in `PROGRESS.md`.
Extra instructions from the user: $ARGUMENTS
