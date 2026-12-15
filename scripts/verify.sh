#!/usr/bin/env bash
# Verification gate (D22/D43): permissions first, then fmt, clippy, tests,
# build, canonical-number consistency, corpus. Stops at first failure.
set -euo pipefail

cd "$(dirname "$0")/.."

echo "== permissions (D43) =="
# Folders 755, files 644; only scripts/*.sh may be executable (755).
bad_dirs=$(find . -path ./.git -prune -o -path ./target -prune -o -type d ! -perm 755 -print)
if [ -n "$bad_dirs" ]; then
    echo "verify: directories not 755:" >&2
    echo "$bad_dirs" >&2
    exit 1
fi
bad_files=$(find . -path ./.git -prune -o -path ./target -prune -o -path ./scripts -prune -o -path ./.env -prune -o -type f ! -perm 644 -print)
if [ -n "$bad_files" ]; then
    echo "verify: files not 644:" >&2
    echo "$bad_files" >&2
    exit 1
fi
bad_scripts=$(find scripts -type f -name '*.sh' ! -perm 755 -print)
if [ -n "$bad_scripts" ]; then
    echo "verify: scripts/*.sh not 755:" >&2
    echo "$bad_scripts" >&2
    exit 1
fi
world_writable=$(find . -path ./.git -prune -o -path ./target -prune -o -perm -o+w -print)
if [ -n "$world_writable" ]; then
    echo "verify: world-writable paths:" >&2
    echo "$world_writable" >&2
    exit 1
fi
if [ -e .env ]; then
    env_perm=$(stat -c %a .env)
    if [ "$env_perm" != "600" ] && [ "$env_perm" != "400" ]; then
        echo "verify: .env must be 600 or 400, got $env_perm" >&2
        exit 1
    fi
fi

echo "== fmt =="
cargo fmt --check

echo "== clippy =="
cargo clippy --locked --all-targets -- -D warnings

echo "== test =="
cargo test --locked

echo "== build =="
cargo build --locked

echo "== canonical numbers =="
# Guard the canonical table in docs/DECISIONS.md ("Angka kanonis kini"):
# key current values must still be present verbatim, and the Rig pin in
# Cargo.toml must match the table. Historical numbers labelled with an era
# or D-number are exempt (precedence rule in DECISIONS.md), so a full
# cross-document audit remains the reviewer's job; this check guards the
# canonical source itself against silent drift.
for value in "0,750" "0,824" "0,37" "7/7" "9.853"; do
    if ! grep -Fq "$value" docs/DECISIONS.md; then
        echo "verify: canonical value '$value' missing from docs/DECISIONS.md" >&2
        exit 1
    fi
done
if ! grep -Fq '"=0.47.2"' Cargo.toml; then
    echo "verify: Cargo.toml does not pin rig = \"=0.47.2\"" >&2
    exit 1
fi

echo "== corpus =="
scripts/check_corpus.sh

echo "verify: ALL GREEN"
