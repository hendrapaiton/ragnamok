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
