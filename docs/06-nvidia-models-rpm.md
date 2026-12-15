# 06. Pemilihan model NVIDIA + anggaran RPM

> Status rujukan: isi dokumen ini menggambarkan keadaan akhir proyek
> (perilaku sistem sampai D52; keputusan sampai D59) — posisi kini di
> checkout ini ditentukan `PROGRESS.md`.

Batas provider (free-tier NVIDIA NIM): **40 request/menit (RPM)**, terkonfirmasi
dari respons langsung. Anggaran ini mengatur desain semua jalur provider.

## Prinsip: RPM menghitung request, bukan teks
Satu request embedding dapat membawa banyak teks (input berupa array), jadi
kepatuhan terutama soal **jumlah panggilan**, bukan ukuran korpus. Satu
`ask` = 1 query embedding + 1 chat; evaluasi meng-embed query per soal,
korpus dibaca dari cache/vector DB.

## Aturan operasional (D24)
1. **Target 30 RPM** (75% dari batas keras) lewat satu rate limiter 2 detik
   di `rag.rs`, di semua jalur (embedding korpus, query, chat).
2. **Batch buatan sendiri: 32 teks/request**, berurutan per irisan. Jangan
   satu panggilan builder untuk seluruh korpus — Rig akan mengirim batch
   besar sekaligus dan menabrak batas.
3. HTTP 429 di-retry dengan backoff yang tetap melewati limiter; chat kini
   juga retry maks. 3× (D52).
4. **Cache adalah penghemat utama:** embedding ulang hanya untuk chunk
   baru/berubah (manifest D31 + tanda tangan vektor D19/D41).

## Model terpilih (terukur, bukan tebakan)
| Peran | Model | Catatan |
|---|---|---|
| Embedding | `nvidia/nemotron-3.5-embed-1b` (D9) | Dimensi 2048 terverifikasi live; satu-satunya kandidat shortlist yang callable di akun ini (kandidat lain 410/404). Asymmetric: wajib `input_type` via wrapper lokal. |
| Chat | `z-ai/glm-5.3-flash` (D49) | Menggantikan `nemotron-3.5-bolt-e4b` (D10) yang berstatus DEGRADED di provider; dipilih dari uji live kandidat kecil yang callable. Override lewat env `NVIDIA_CHAT_MODEL`. |

Varian 8B ditolak untuk awal: tidak menghemat RPM (request tetap 1 per
panggilan) dan lebih lambat. Model khusus Inggris tidak dipakai — retrieval
Bahasa Indonesia membutuhkan model multilingual.

## Fine-tuning (D25)
Eksperimen saja, pasca-MVP, dan hanya bila pengukuran baseline menunjukkan
mismatch bahasa domain (bukan masalah chunking/retrieval). Golden set tidak
boleh masuk data latih. Pada korpus berjalan gerbang ini belum terpicu
(lihat `docs/08-fase5-audit.md`).
