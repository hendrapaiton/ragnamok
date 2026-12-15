#!/usr/bin/env bash
# Corpus gate (D18): poppler must exist first, then the default IDX corpus
# must hold 8 PDFs (case-insensitive recursive search under data/) and every
# PDF must have a text layer (pdftotext yields >10 words).
set -euo pipefail

cd "$(dirname "$0")/.."

for tool in pdftotext pdffonts; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "check_corpus: missing $tool (install poppler-utils)" >&2
        exit 1
    fi
done

CORPUS_DIR="data/IDX_Financial_Statements"
if [ ! -d "$CORPUS_DIR" ]; then
    echo "check_corpus: corpus dir not found: $CORPUS_DIR" >&2
    exit 1
fi

# Case-insensitive *.pdf discovery under data/ (D18), expected in default dir.
mapfile -t PDFS < <(find "$CORPUS_DIR" -type f -iname '*.pdf' | sort)
if [ "${#PDFS[@]}" -ne 8 ]; then
    echo "check_corpus: expected 8 PDFs in $CORPUS_DIR, found ${#PDFS[@]}" >&2
    exit 1
fi

for pdf in "${PDFS[@]}"; do
    words=$(pdftotext "$pdf" - 2>/dev/null | wc -w)
    if [ "$words" -le 10 ]; then
        echo "check_corpus: no text layer in $pdf (~$words words)" >&2
        exit 1
    fi
done

echo "check_corpus: OK (${#PDFS[@]} PDFs with text layer in $CORPUS_DIR)"
