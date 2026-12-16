# 01. Architecture

> Reference status: this document describes the project's final state
> (system behavior through D52; decisions through D59) — the current
> position in this checkout is determined by `PROGRESS.md`.

## Data flow
```
sync:  ingest -> scan *.pdf + *_Instance.zip in the corpus -> compare hashes
       with index_cache/chunks.json + xbrl.json -> parse only new/changed
       files, drop deleted ones -> embed only new chunks into vectors.db (D19/D41)
ask:   read the index from ingest (no sync, D40); question -> XBRL router hit?
         yes -> deterministic answer from code + instance+concept+period citation
         no  -> best dense cosine after issuer filter >= 0.37?
           no  -> "Tidak ada di dokumen." (no LLM call)
           yes -> D42 two-stage context (4 reranked lexical + dense, 6 total) -> Rig Agent
       code prints citations from used chunk/instance metadata (not the LLM)
```

Note: the abstain gate reads the best dense score *after* the issuer
filter (D47) with threshold 0.37 from live calibration D48 (weakest
positive 0.5283 vs negative Q7 0.2064). `--dir` isolation: the XBRL path
requires the source archive's content hash to match the cache, the RAG
path requires every indexed document to exist in `--dir` (D46/D47) —
both fail closed with a *run ingest first* message.

## Modules
| File | Responsibility | Must not |
|---|---|---|
| `src/main.rs` | CLI parsing (`clap`), `ask`/`eval` orchestration, printing results/citations | business logic (retrieval, parsing, embedding) |
| `src/ingest.rs` | reading PDFs (plain/columns/selective OCR D38), generic chunker, building `Chunk`s; parsing XBRL instances into `XbrlDocument` | know about Rig or embedding |
| `src/rag.rs` | env/`.env` config, manifest sync + XBRL cache, NVIDIA embedding + dense search, XBRL router/formatting, chat agent (retry max. 3×, D52) | read raw PDFs |
| `src/store.rs` | SQLite + sqlite-vec vector store (`vectors.db`, D41): validates model+prefix+dimension signature, upsert, exact cosine search | know about BM25/textual queries |
| `src/retrieval.rs` | tokenizer, BM25 index, lexical reranker (100 candidates), issuer filter, two-stage `merge_context` (D42) | call APIs/models |
| `src/eval.rs` | golden 9 questions + holdout 17 questions, recall@3/MRR metrics | change retrieval behavior |

## Data contract
```rust
pub struct Chunk {
    pub chunk_id: String,       // stable FNV-1a content hash (D19)
    pub doc_id: String,         // path relative to the corpus root
    pub title: String,          // cover title or file name
    pub file: String,           // original file name
    pub page: u32,              // 1-based
    pub section: Option<String>,// applicable detected heading
    pub text: String,           // original chunk text
}
```
Embedded/searched text = `embedded_text()`:
`format!("[{doc_id} | {title} | {section|-}] {text}")` — prefix v3 includes
the section name (D42). The prefix is mandatory: a bare text fragment does
not name its document. The format version lives in `PREFIX_VERSION`
(`rag.rs`).

Generic chunking (D31): coordinate-based column extraction for all PDFs,
then line packing ≤500 characters (`MAX_CHARS`, D33) with flushes at
detected headings; document numbers/attestations are now found from
header-page text as-is (chunked as ordinary text).

`chunk_id` (D19): deterministic hash stable across runs over
`(doc_id, page, section, occurrence index, text)` — explicit FNV-1a
(`stable_hash_hex`/`hash_hex`), not `DefaultHasher`, which is not
guaranteed stable across compiler versions.

Production vectors live in `index_cache/vectors.db` (D41, owned by
`store.rs`). The signed table is `"{model}|{prefix_version}|{dim}"`: on
open the signature is validated; a mismatch means a stale DB — its
contents are dropped and rebuilt with a warning, never used silently
(D19). The old JSON cache survives only as a one-time migration source
in `rag.rs`.

## `ask` output
Always contains the answer, followed by a source list `doc_id, hal. N`.

Citations are deterministic (D14): `doc_id` and `page` come from the
metadata of selected context chunks and are printed by code, not written
by the LLM. Since D52, when the answer quotes figures of ≥6 digits, only
chunks containing those figures are cited (fallback to all chunks when
there is no figure/match — never zero), and the preamble forbids
speculating about reasons for number differences. When the model itself
abstains, the `Sumber:` list is not printed.

Corpus manifest (D31): `index_cache/chunks.json` stores per document
`doc_id`, file content hash, `chunker_version`, status (`Ok`/`Failed`),
and parsed chunks. Sync reuses chunks whose hash and version match; a
version change forces re-chunking. One active corpus: changing `--dir`
replaces the state. The XBRL manifest (D37, `index_cache/xbrl.json`)
uses the same hash pattern; the numeric router answers only from
dimension-less contexts and only when company+concept+period is unique.

## BM25 tokenization (D23, adjusted by D42)
BM25 is computed over exactly the same text as dense embedding (prefix +
text). The rules are deliberately plain:
- Unicode lowercase first.
- Token = maximal run of Unicode alphanumeric characters; everything
  else is a separator. Document codes split per hyphen segment (D42 also
  unifies thousand separators) — questions are judged by co-occurrence
  of the segments.
- No stopwords and no stemming in the baseline.
- Section-title field boost (BM25F-style): section-name tokens are
  counted three times in total so queries naming a section find its chunk.
- The tokenization function is pure in `retrieval.rs` (no model), unit-tested.

## Principles
- Pure functions for logic (chunking, parsing, lexical retrieval) so they
  are testable without a model.
- Errors with context: `.with_context(|| format!("reading {path}"))`.
- Async only in `rag.rs` and `main.rs` (Rig uses `tokio`). `ingest.rs`,
  `retrieval.rs`, and `store.rs` are synchronous.
