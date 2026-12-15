# 09. Catatan belajar: seluruh perjalanan proyek IDX-RAG

Dokumen ringkasan untuk dibaca ulang — **bukan sumber kebenaran**. Detail
dan versi kanonis tiap hal ada di dokumen sumbernya (ditautkan di bawah);
bila ringkasan ini dan dokumen sumber berbeda, dokumen sumber yang menang.
Perilaku sistem yang digambarkan `docs/00`–`docs/10` adalah status rujukan
keadaan akhir proyek; posisi kini di checkout ini ditentukan `PROGRESS.md`.

## Cheat sheet menjalankan
```
scripts/verify.sh                                   # gerbang: permissions, fmt, clippy, test, build, corpus
cargo run -- ingest                                 # sync + embed korpus default
cargo run -- --dir <korpus-lain> ingest             # korpus lain
cargo run -- ask "<pertanyaan>"                     # baca index saja (D40), tidak sync
cargo run -- ask --retrieve-only "<pertanyaan>"     # inspeksi retrieval tanpa LLM
cargo run -- ask --eval                             # metrik golden+holdout per metode
cargo run -- ingest --dump / --dump-chunks          # inspeksi ekstraksi/chunking
```
Key model dibaca dari env/`NVIDIA_API_KEY`; jalur numerik XBRL tidak
membutuhkan API key sama sekali.

## Baca di sumbernya (tidak diduplikasi di dokumen ini)

- Peta modul, kontrak data, dan prinsip arsitektur: `docs/01-architecture.md`
- Kriteria tiap fase dan status rujukan: `docs/04-roadmap.md`
  (posisi eksekusi kini: `PROGRESS.md`)
- Angka kini yang kanonis: seksi **"Angka kanonis kini"** di
  `docs/DECISIONS.md`
- Keputusan per topik: seksi-seksi di `docs/DECISIONS.md`
  (Fondasi, Data & korpus, Retrieval & jawaban, Jalur numerik XBRL,
  Fase 5 (stretch), Tata kelola repo & dokumen)
- Batasan terbuka: seksi F-series di `docs/DECISIONS.md` dan
  "Status kini dan terbuka" di `docs/04-roadmap.md`

## Pelajaran Rust dari proyek ini
- **Ownership/borrow**: `Chunk` adalah data polos sinkron di `ingest.rs`;
  hanya `rag.rs`/`main.rs` yang async — batas modul mengikuti kepemilikan
  kerja, bukan sekadar file.
- **Traits**: antarmuka store/vector diganti implementasi (memori → SQLite)
  tanpa mengubah pemanggil — trait dipakai saat ada dua implementasi nyata.
- **Error handling**: `anyhow::Result` + `.with_context(...)` di semua jalur
  produksi; `unwrap`/`expect` dilarang lint di luar test (D15).
- **Fungsi murni**: tokenisasi, chunking, reranking adalah fungsi tanpa
  model → diuji unit cepat tanpa API key.
