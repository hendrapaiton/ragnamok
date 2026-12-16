---
name: keamanan-lokal
description: Local security review for this CLI — secrets/API keys, file permissions, --dir corpus isolation, untrusted PDF/ZIP parsing, and leaks via logs/Debug output. Use for security audits, security questions, or before releasing/sharing artifacts.
---

# Security

Inspect with evidence from real code/permissions; report per finding
with severity and a short reproduction:

1. **Secrets**: API keys only from env/`.env` (mode 600); never logged,
   never in config `Debug` output, never committed (`index_cache/`,
   `models/`, `.env` are in `.gitignore`).
2. **Permissions (D43)**: no world-writable entries; only `scripts/*.sh`
   executable; verify.sh's first step enforces this.
3. **Corpus isolation**: a wrong/empty `--dir` is rejected on both paths
   (RAG `all`, XBRL content hash — D46/D47), never silently reading
   another corpus.
4. **Untrusted input**: a corrupt PDF/XBRL zip must not panic or fail
   the whole corpus; one hostile file is isolated as `Failed`. Watch
   for unbounded sizes when extracting archives.
5. **Output**: citations come from code metadata, not model generation
   (D14); numeric answers are formatted by code from parsed facts, not
   LLM invention.
