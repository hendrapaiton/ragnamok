#![allow(dead_code)]
//! Local performance harness (D51, exception to the source-file list in
//! AGENTS.md rule 3). Measures the offline retrieval paths only — no
//! provider calls: BM25 index build, BM25 search per query, and the
//! reranked-search stage. Run `cargo bench` after `cargo run -- ingest`
//! (needs index_cache/chunks.json).

use criterion::{criterion_group, criterion_main, Criterion};
use serde::Deserialize;
use std::hint::black_box;
use std::path::PathBuf;

#[path = "../src/ingest.rs"]
mod ingest;
#[path = "../src/retrieval.rs"]
mod retrieval;

#[derive(Deserialize)]
struct ManifestStub {
    entries: Vec<EntryStub>,
}

#[derive(Deserialize)]
struct EntryStub {
    chunks: Vec<ingest::Chunk>,
}

fn load_chunks() -> Vec<ingest::Chunk> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("index_cache/chunks.json");
    let raw = match std::fs::read_to_string(&path) {
        Ok(r) => r,
        Err(e) => panic!(
            "read {} failed ({e}); run `cargo run -- ingest` first",
            path.display()
        ),
    };
    let manifest: ManifestStub = match serde_json::from_str(&raw) {
        Ok(m) => m,
        Err(e) => panic!("parse {} failed: {e}", path.display()),
    };
    manifest
        .entries
        .into_iter()
        .flat_map(|e| e.chunks)
        .collect()
}

fn bench_all(c: &mut Criterion) {
    let chunks = load_chunks();
    let queries: Vec<&str> = [
        "Berapa total aset Bank Central Asia per 31 Maret 2025?",
        "Berapa laba bersih Bank Central Asia pada triwulan I 2025?",
        "Berapa total aset Telkom Indonesia per 31 Maret 2025?",
        "Berapa total aset GoTo Gojek Tokopedia per 31 Maret 2025?",
        "Dokumen apa yang memuat laporan posisi keuangan konsolidasian Telekomunikasi Indonesia per 31 Maret 2025?",
        "Berapa jumlah pendapatan bunga dan syariah Bank Central Asia pada triwulan I 2025?",
        "Berapa jumlah aset lancar GoTo Gojek Tokopedia per 31 Maret 2025?",
        "Berapa jumlah aset tidak lancar Telkom Indonesia per 31 Maret 2025?",
    ]
    .to_vec();
    let index = retrieval::Bm25Index::build(&chunks);

    c.bench_function("bm25_index_build", |b| {
        b.iter(|| retrieval::Bm25Index::build(black_box(&chunks)));
    });
    c.bench_function("bm25_search_all", |b| {
        let mut i = 0usize;
        b.iter(|| {
            let q = queries[i % queries.len()];
            i += 1;
            black_box(index.search(q).len())
        });
    });
    c.bench_function("reranked_search", |b| {
        let mut i = 0usize;
        b.iter(|| {
            let q = queries[i % queries.len()];
            i += 1;
            black_box(retrieval::reranked_search(&index, &chunks, q).len())
        });
    });
}

criterion_group!(benches, bench_all);
criterion_main!(benches);
