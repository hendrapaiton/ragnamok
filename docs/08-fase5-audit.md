# 08. Audit Fase 5 (stretch): embedder lokal, fine-tuning, deploy

Status: audit selesai; adopsi hanya seperlunya (jalur lokal opsional).
Submission issue Rig dan deploy apa pun membutuhkan akun eksternal pengguna
dan tidak dilakukan dari sini.

> **Label era untuk semua angka eksperimen di dokumen ini:** pengukuran
> di seksi 1 dilakukan pada **korpus awal proyek (15 dokumen pra-D32)**,
> bukan korpus IDX kini — korpus awal itu sudah dihapus permanen pada D32
> (lihat `docs/02-corpus.md`). Angka kini ada di seksi "Angka kanonis
> kini" di `docs/DECISIONS.md`; jangan mencampur kedua eranya.
> **Relevansi praktis tersisa: justifikasi historis keputusan D29 saja.**
> Pengukuran ulang tidak mungkin — korpus awal sudah dihapus permanen
> (D32) dan tidak ada di checkout ini — sehingga angka-angka di dokumen
> ini tidak akan diperbarui dan tidak boleh menjadi dasar keputusan
> embedder lokal baru tanpa eksperimen baru pada korpus kini.

## 1. Embedder lokal bawaan Rig (0.47.2, terverifikasi crates.io + source)
- `rig-candle` 0.47.2 adalah **completion** lokal (Llama, SmolLM2, Qwen3),
  **bukan embedding** — asumsi “embedding dengan candle” gugur untuk versi ini.
- `rig-fastembed` 0.47.2 adalah integrasi fastembed-rs (ONNX); model diunduh
  dari Hugging Face saat pertama dipakai, runtime ONNX saat build.

Eksperimen terukur pada korpus awal proyek — 15 dokumen pra-D32 yang
kemudian dihapus permanen (D32), dengan set soal era itu — lewat fitur
opsional `local-embed` (default **mati**):

| Metode | recall@3 | MRR |
|---|---|---|
| NVIDIA nemotron-embed-1b (remote) | 0.706 | 0.641 |
| Lokal MultilingualE5Small via rig-fastembed (384d) | **0.912** | **0.834** |
| BM25 (baseline) | **1.000** | 0.971 |

Jangan bandingkan langsung dengan angka korpus IDX kini (BM25 mentah
0,375; dense mentah 0,125 — `docs/DECISIONS.md`, "Angka kanonis kini",
D42): korpus dan set soalnya berbeda era.

Kegagalan dense (lokal maupun remote) terkonsentrasi pada pertanyaan kode
eksak — kelemahan semantik yang sama, bukan mismatch bahasa domain.

Keputusan (D29): jalur lokal dipertahankan sebagai **opsi offline**
(feature-gated, tidak mengubah build default, bukan gerbang abstain —
margin gerbang lokal terlalu tipis dibanding cosine NVIDIA).

## 2. Fine-tuning: gerbang D25 tidak terpicu
Error analysis menunjukkan kegagalan dense adalah pertanyaan kode eksak
(lexical), bukan mismatch bahasa domain korpus. Tidak ada bukti mismatch
bahasa yang menjadi syarat D25 — eksperimen fine-tuning **tidak dijalankan**.
Golden set juga tidak boleh masuk data latih dalam kondisi apa pun.

## 3. Vector store alternatif (sudah dieksekusi di D41)
Perbandingan store di belakang antarmuka yang sama selesai dengan pilihan
SQLite + sqlite-vec (`src/store.rs`): satu file, tanpa server, cukup untuk
±10 ribu chunk. Alternatif yang ditolak terukur: server eksternal (perlu
proses terpisah) dan store yang lebih berat.

## 4. Deploy
Pasca-MVP saja, hanya bila syarat D26 terpenuhi: artifact index pra-embed,
korpus privat di luar git, proteksi kuota 40 RPM di endpoint publik.
Core CLI yang sama menjadi basisnya; host pengembangan (`docs/07-host-resources.md`) bukan
tempat melayani.

## 5. Addendum audit eksekusi ulang (2026-12-15, korpus IDX kini)

Eksperimen baru pada korpus IDX berjalan (11.071 chunk yang sama persis
dengan jalur NVIDIA; scratch di luar repo, `rig-fastembed =0.47.2`
langsung, model `MultilingualE5Small` 384d, teks embed mentah tanpa
prefix E5 `query:`/`passage:` — keterbatasan yang dicatat):

| Metode | recall@3 | MRR | Waktu embed 11.071 chunk |
|---|---|---|---|
| BM25 (Fase 3) | 0,250 | 0,126 | — (lokal instan) |
| NVIDIA nemotron (remote) | 0,125 | 0,054 | 12m22s (didominasi limiter D24) |
| Lokal MultilingualE5Small | **0,000** | **0,007** | 264 dtk (42 teks/dtk, CPU) |

Temuan pendukung:

- `rig-candle 0.47.2` diverifikasi ulang dari source: ekspornya API
  generasi/completion (`GenerationConfig`, `CandleCompletionResponse`),
  tidak ada API embedding — klaim seksi 1 tetap benar.
- Skor cosine lokal terkompresi (terbaik per soal 0,89–0,93 termasuk
  negatif) — margin gerbang abstain lokal memang tipis seperti dicatat
  D29, dan di korpus numerik IDX ini kualitasnya jauh di bawah remote.
- Beban adopsi lokal: unduhan model 465 MB (ke `.fastembed_cache/` di
  direktori kerja secara default — artefak eksperimen sudah dibuang) +
  unduhan biner ONNX Runtime saat build (`ort-download-binaries`).

Keputusan eksekusi ulang (D63): embedder lokal **tidak** menjadi jalur
produksi maupun dependensi proyek (bukan sekadar feature mati) — hanya
dibuka lagi bila kebutuhan offline muncul, dengan eksperimen +
kalibrasi baru. Gerbang fine-tuning D25 tetap tidak terpicu: kegagalan
retrieval Fase 3–4 terkonsentrasi pada soal numerik/kode eksak (BM25
juga lemah di sana), bukan mismatch bahasa domain; golden set tetap
dilarang masuk data latih. Deploy web tetap pasca-MVP: syarat D26 belum
terpenuhi (korpus sampel justru ter-commit di repo ini, belum ada
artifact index yang dibagikan, belum ada proteksi kuota endpoint publik).
