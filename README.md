# IDX-RAG

CLI RAG kecil berbasis Rust + Rig (`rig =0.47.2` terpin) untuk menjawab
pertanyaan tentang koleksi PDF ber-text-layer — bawaan: sampel laporan
keuangan IDX di `data/IDX_Financial_Statements/` (8 PDF + 3 instance XBRL;
korpus lain lewat `--dir`). Setiap jawaban menyebut sumbernya (dokumen,
halaman); pertanyaan numerik terpetakan dijawab **deterministik dari
instance XBRL tanpa LLM**.

Proyek ini sekaligus wahana belajar menjadi kontributor Rig: dikerjakan
satu fase per sesi, API Rig selalu diverifikasi dari source versi terpin
(`rig-scout`), dan gerbang `scripts/verify.sh` harus hijau sebelum fase
dinyatakan selesai. **Roadmap resmi (Fase 0–9 + pasca-Fase 9 D38–D52)
sudah tuntas** di checkout ini — status dan batasan terbukanya tercatat
di `PROGRESS.md` dan `docs/DECISIONS.md` (D1–D68).

## Cara menjawab (tiga lapis)

1. **XBRL deterministik** — pertanyaan numerik terpetakan (total aset,
   aset lancar/tidak lancar, laba bersih, pendapatan bunga) dijawab kode
   dari instance XBRL korpus: unik per perusahaan × konsep × periode,
   sitasi instance+konsep+periode. Di luar pola → lanjut lapis 2.
2. **Gerbang abstain** — skor dense terbaik *pasca-filter emiten* di bawah
   ambang terkalibrasi (0,3921) ⇒ “Tidak ada di dokumen.”, tanpa memanggil LLM.
3. **Jawaban LLM dari konteks** — konteks dua tahap (4 chunk leksikal
   ter-rerank + 2 dense, maks. 6), sitasi dicetak **kode** dari metadata
   chunk terpakai (dipersempit ke chunk pemuat figur yang dikutip).

## Prasyarat & mulai cepat

- Rust dengan toolchain terpin (`rust-toolchain.toml`, 1.99.0), `poppler-utils`
  (`pdftotext`, `pdffonts`, `pdftoppm`); opsional `tesseract-ocr` untuk fallback OCR.
- Salin contoh env lalu isi kunci NVIDIA (mode 600, dijaga gerbang verify):

  ```bash
  cp .env.example .env && chmod 600 .env   # isi NVIDIA_API_KEY
  ```

- Pertama kali, sinkronkan manifest + embed korpus (sekitar ±12 menit —
  372 request embedding melewati limiter 2 dtk/request, anggaran 30 RPM):

  ```bash
  cargo run -- ingest
  ```

## Perintah utama

```
scripts/verify.sh                  # permissions, fmt, clippy, test, build, corpus
cargo run -- ingest                # sync manifest + XBRL, embed yang belum ada vektornya
cargo run -- ingest --no-embed     # sync manifest/XBRL saja (tanpa provider)
cargo run -- ask "<pertanyaan>"    # jawab dari index (read-only; tidak pernah sync, D40)
cargo run -- ask --retrieve-only "<pertanyaan>"   # top-5 dense + skor + sumber
cargo run -- ask --eval x          # BM25 vs reranked vs dense + holdout + XBRL + timing
cargo run -- ask --eval --bm25-only x             # bagian offline saja
cargo run -- --dir <korpus-lain> ask "<pertanyaan>"
```

Diagnostik ingest: `--dump <file.pdf> [--columns]` (teks per halaman),
`--dump-chunks` (ringkasan chunking per dokumen), `--dump-chunks-json <path>`
(ekspor chunk JSON untuk audit). Benchmark lokal: `cargo bench`
(`benches/perf.rs`, butuh `index_cache/chunks.json` dari `ingest`).

> `ask` hanya membaca index yang dibangun `ingest`. `--dir` yang belum
> terindeks atau berubah sejak ingest ditolak dengan pesan
> “run ingest first” — tidak ada sync diam-diam di jalur baca.

## Kualitas terukur (korpus IDX kini, ingat batasannya)

| Jalur | Hasil |
|---|---|
| XBRL numerik golden | **7/7 eksak** deterministik |
| BM25 mentah (golden) | recall@3 0,375 · MRR 0,292 |
| Dense terfilter emiten (golden) | recall@3 0,250 · MRR 0,299 |
| Reranked holdout (17 soal, gerbang CI ≥ 0,8) | **0,294 — FAIL, terdokumentasi** |
| Benchmark lokal (optimized) | build 116 ms · search 5,47 ms/q · reranked 6,05 ms/q |

Batasan terbuka yang diakui (detail di `docs/DECISIONS.md` F-series):
set ukur kecil dan non-blind; belum ada gate jawaban end-to-end otomatis
(metrik = recall@3/MRR proksi konteks); angka di luar peta XBRL tetap
lemah di retrieval; sitasi berpresisi per figur, belum per klaim.
Dua varian reranker leksikal diukur *menurunkan* kualitas dan ditolak —
tahap leksikal memakai urutan BM25 apa adanya.

## Struktur kode

| File | Tanggung jawab |
|---|---|
| `src/main.rs` | CLI (`clap`), orkestrasi `ingest`/`ask`, cetak jawaban+sitasi |
| `src/ingest.rs` | ekstraksi PDF (plain/kolom/campuran-per-halaman/OCR selektif), chunker generik, parser XBRL |
| `src/rag.rs` | config env, manifest sync + cache XBRL, embedding NVIDIA via Rig, router XBRL, agent chat |
| `src/store.rs` | vector store SQLite+sqlite-vec (`index_cache/vectors.db`), exact cosine |
| `src/retrieval.rs` | tokenizer, BM25, reranker top-100, filter emiten, konteks dua tahap |
| `src/eval.rs` | golden 9 soal + holdout 17 soal, metrik recall@3/MRR |

State lokal (tidak pernah ter-commit): `index_cache/` (manifest JSON,
cache XBRL, `vectors.db`), `.env`. Korpus di `data/` bersifat read-only.

## Peta dokumen (`docs/`, urut baca)

00 gambaran umum · 01 arsitektur · 02 korpus · 03 catatan Rig ·
04 roadmap (kriteria + urutan eksekusi; semua fase selesai/berhenti-di-
gerbang tercatat di sana) · 05 evaluasi · 06 model NVIDIA & anggaran RPM ·
07 sumber daya host · 08 audit Fase 5 · 09 catatan belajar ·
10 spike XBRL · `DECISIONS.md` (log D1–D68)

File pendukung agen AI ada di `AGENTS.md` (aturan utama) dan `.opencode/`
(agents: `rig-scout`, `reviewer`, `tutor`; commands: `next`, `phase-done`,
`verify`, `explain`; skills opsional).
