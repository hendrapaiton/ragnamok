# PROGRESS — status terkini (baca ini dulu)

Terakhir diperbarui: 2026-12-16 — **Pasca-Fase 9 (D38–D52) selesai**:
irisan 3 (D50 timing + D51 criterion) terpasang dan terukur; sweep akhir
per keputusan di Log sesi (D68). Dua batasan terdokumentasi tetap
terbuka: reranker D42 ditolak pengukuran, gerbang holdout FAIL (0,294).
`verify.sh` hijau. README dipoles ke keadaan final; roadmap selesai dan
keputusan lanjutan milik user. (Reset titik mulai
dari 0, penataan
ulang repo D55/D56, audit konsistensi S1–S9/B1–B3/R1–R7, dan pin eksak
plugin Superpowers D59 tetap tercatat di Log sesi.)

## Status fase

> **Baca status dalam dua lapis — jangan tertukar.**
> - **Posisi kini (checkout ini): mulai dari 0.** Kotak centang di bawah
>   adalah satu-satunya penanda progres eksekusi di checkout ini; saat ini
>   Pasca-Fase 9 (D38–D52) selesai; roadmap habis, menunggu keputusan user.
> - **Status rujukan (`docs/04-roadmap.md`): keadaan akhir yang pernah
>   dicapai proyek** sebelum repo ditata ulang untuk mulai dari 0
>   (D55/D56) — perilaku sistem tercatat sampai D52, keputusan sampai D59.
>   Label *selesai* / *berhenti di gerbang* di `docs/04` dan perilaku jadi
>   yang digambarkan `docs/00`–`docs/10` adalah arsip target rujukan itu,
>   **bukan** tanda bahwa fase terkait sudah dikerjakan di checkout ini.

- [x] **Fase 0: Scaffold** — selesai di checkout ini (lihat Log sesi)
      *(rujukan docs/04: selesai)*
- [x] Fase 1: PDF ke teks — selesai di checkout ini (lihat Log sesi)
      *(rujukan: selesai)*
- [x] Fase 2: Chunk + metadata — selesai di checkout ini (lihat Log sesi)
      *(rujukan: selesai, digenerikkan lagi di Fase 6)*
- [x] Fase 3: Embedding dan retrieval (tanpa LLM) — selesai di checkout
      ini (lihat Log sesi) *(rujukan: selesai)*
- [x] Fase 4: Jawaban dengan sitasi — selesai di checkout ini (lihat Log
      sesi) *(rujukan: selesai)*
- [x] Fase 5 (stretch): Murni Rust — selesai sebagai audit di checkout
      ini (lihat Log sesi) *(rujukan: selesai sebagai audit)*
- [x] Fase 6: Korpus generik + sync manifest — selesai di checkout ini
      (lihat Log sesi) *(rujukan: selesai)*
- [x] Fase 7: Tuning retrieval korpus IDX — **berhenti di gerbang**
      (lihat Log sesi; rujukan: berhenti di gerbang)
- [x] Fase 8: Halaman tabel — **berhenti di gerbang** (lihat Log sesi;
      rujukan: berhenti di gerbang)
- [x] Fase 9: Jalur numerik XBRL — selesai di checkout ini (lihat Log
      sesi) *(rujukan: selesai)*
      ← berikutnya (pasca-Fase 9 bertahap), menunggu OK user

Pasca-Fase 9 (D38–D52) selesai berurutan di checkout ini dalam 3 irisan
(lihat Log sesi). Roadmap resmi habis di sini.

Kriteria tiap fase: `docs/04-roadmap.md`. Aturan kerja: `AGENTS.md`.

## Checklist mulai dari 0 (Fase 0) — selesai
- [x] `rustc`/`cargo` tersedia; toolchain terpin (`rust-toolchain.toml`)
- [x] `poppler-utils` terpasang (`pdftotext`, `pdffonts`)
- [x] `git init` sudah dilakukan
- [x] Korpus default ada di `data/IDX_Financial_Statements/` dan
      `scripts/check_corpus.sh` hijau
- [x] `cargo init` di folder ini (tanpa subfolder baru)
- [x] `rig = "=0.47.2"` + `default-features = false` di `Cargo.toml`;
      `cargo fetch`; API diverifikasi `rig-scout` dari source registry
- [x] Dep lints anti-unwrap/anti-expect aktif (D15); `Cargo.lock` ter-commit
- [x] `main.rs` punya subcommand `ingest` + `ask` (kosong)
- [x] `scripts/verify.sh` hijau, lalu berhenti dan minta OK user

## Log sesi
- 2026-12-16: **Polesan dokumentasi akhir (pilihan (a) user).** `README.md`
  ditulis ulang dari instruksi “mulai dari 0” menjadi dokumentasi keadaan
  final: tiga lapis jawaban (XBRL → gerbang abstain → konteks dua tahap),
  mulai cepat dengan `.env` + estimasi embedding pertama yang benar
  (372 request untuk 11.893 chunk), tabel perintah lengkap termasuk flag
  operasional, tabel kualitas terukur apa adanya (termasuk gerbang
  holdout FAIL 0,294), struktur kode, dan peta dokumen ke D1–D68.
  Tidak ada perubahan kode. `verify.sh` ALL GREEN.
- 2026-12-16: **Pasca-Fase 9 irisan 3 selesai (D50/D51) — roadmap tuntas.**
  D50: `Instant` timing per seksi di `--eval` (load chunks 98 ms; BM25
  build+golden 787 ms; reranked golden+holdout 1.019 ms; dense
  ensure+queries 5.868 ms — build debug, kelas orde saja). D51:
  `benches/perf.rs` + criterion `=0.8.2` (dev-dependency, harness=false;
  modul sumber via `#[path]` tanpa target lib baru), terukur optimized
  pada 11.893 chunk: build **116 ms**, search_all **5,47 ms/q**,
  reranked **6,05 ms/q** (banding referensi D51: 123 ms / 3,24 / 1,86
  pada korpus berbeda). Sweep akhir D52 (D68): D38 OCR selektif ✓,
  D39 nama idx-rag ✓, D40 sync hanya di ingest ✓, D41 SQLite+sqlite-vec ✓,
  D42 struktur dua tahap ✓ tetapi reranker ditolak pengukuran dan
  gerbang holdout ≥0,8 FAIL (0,294) — batasan terbuka terdokumentasi,
  bukan klaim selesai; D43 gerbang izin ✓; D44 dokumen cermin kode ✓
  (addendum bertanggal); D45 routing “jumlah aset” ✓; D46/D47 isolasi
  `--dir` kedua jalur + filter emiten + alias ✓; D48 threshold
  terkalibrasi ulang **0,3921** pada pipeline ini ✓; D49 model chat
  glm-5.3-flash ✓; D50/D51 (entri ini) ✓; D52 sitasi per figur, preamble,
  retry chat 3× (+ retry embed 3×, D67), tes live `#[ignore]`,
  set non-blind diterima sebagai batasan F-series ✓.
  `verify.sh` ALL GREEN termasuk target bench. Berhenti: roadmap resmi
  (Fase 0–9 + pasca D38–D52) habis — keputusan lanjutan milik user.
- 2026-12-15: **Pasca-Fase 9 irisan 2 selesai (D42/D46/D47/D48), gerbang
  holdout FAIL tercatat.** Konteks jawaban dua tahap: 4 leksikal +
  2 dense (dedup, maks 6); dense & gerbang abstain pasca-filter emiten
  (deteksi token inti judul `PT …`, alias telekomunikasi). Dua varian
  reranker diukur degradasi golden 0,375→0,125 dan **ditolak** — tahap
  leksikal mempertahankan urutan BM25 top-100. Holdout 17 parafrase
  (tidak untuk tuning): reranked recall@3 **0,294 → gerbang CI ≥0,8
  FAIL** pada pipeline ini (referensi 0,824 via chunker v9 mereka).
  Dense terfilter: recall@3 0,250, MRR 0,299; kalibrasi ulang D48
  (0,5384 vs 0,2457) → threshold tetap **0,3921**. Judul dipotong ke
  span `PT … Tbk` (chunker v4/prefix v3; BM25 tak berubah 0,375/0,292).
  Dua bug live diperbaiki: reset store basi-prefix segera (tes regresi
  offline) dan retry embedding per-batch 3× (502 provider di menit±7
  re-embed; lulus 12m54s). Isolasi `--dir` (D46) terpenuhi mekanisme
  Fase 6/9 (himpunan+hash kedua jalur, gagal-tertutup). `verify.sh`
  ALL GREEN. Berhenti sebelum irisan 3.
- 2026-12-15: **Pasca-Fase 9 irisan 1 selesai (D38 + D41).** D38: OCR
  selektif via `pdftoppm`+`tesseract` (5.5.0 terpasang di host; `ind+eng`
  bila data bahasa tersedia) hanya untuk dokumen <10 halaman & <10 kata
  hasil ekstraksi — selain itu tetap Failed terisolasi. Diterapkan di
  jalur sync produksi (`extract_pages_for_chunking`); smoke live OCR
  pada surat korpus hijau (`#[ignore]` test). D41: `src/store.rs`
  SQLite+sqlite-vec (vec0, cosine), tanda tangan divalidasi saat dibuka,
  migrasi sekali jalan dari `vectors.json` lama (11.893 vektor, DB
  97 MB vs JSON 272 MB, artefak `.migrated` dibuang setelah eval
  identik), batas KNN vec0 4096 di-clamp di `search`. Angka eval
  tidak berubah (BM25 0,375/0,292; dense 0,250/0,297; XBRL 7/7).
  `verify.sh` ALL GREEN. Berhenti sebelum irisan D42.
- 2026-12-15: **Fase 9 selesai.** Parser XBRL streaming di `ingest.rs`
  (`zip` 2.6.1 deflate-only + `quick-xml` 0.42 — API 0.42 string-based:
  `read_event_into`, atribut `Cow<str>`; diverifikasi pada source crate).
  Fakta moneter (ber-`unitRef`) diparsing per konteks: periode
  instant/duration, flag berdimensi via `<scenario>`/`<segment>`;
  konsep terkonfirmasi dari instance asli: `Assets`, `CurrentAssets`,
  `NonCurrentAssets` (kapital C!), `ProfitLoss`, `InterestIncome`;
  nama entitas dari DEI `EntityName`. Cache `index_cache/xbrl.json`
  pola hash yang sama dengan manifest (D37): sync mengisolasi arsip
  rusak, load read-only memvalidasi hash (gagal-tertutup). Router
  deterministik di `rag.rs`: frasa konsep (spesifik dulu) × periode
  (“per 31 Maret 2025” instant; “triwulan I 2025” duration) × perusahaan
  (token inti nama entitas ⊆ pertanyaan, alias
  telekomunikasi→telkom) — hanya menjawab bila tepat satu nilai berbeda
  pada fakta **tanpa dimensi**; selain itu fallthrough ke jalur RAG.
  Jawaban dicetak kode dengan sitasi instance+konsep+periode+satuan.
  Live: **7/7 soal numerik golden eksak** (Q1,Q2,Q3,Q4,Q6,Q8,Q9 sebagai
  ask langsung maupun seksi XBRL di `--eval`: `XBRL: 7/7 eksak`), Q7
  tetap abstain via gerbang dense. Sync XBRL pertama: 3 dokumen,
  4.695 fakta. Tes baru: parser sintetis + instance BBCA asli, router
  (unik/alias/ambigu/dimensi), parsing periode, lifecycle cache XBRL.
  `verify.sh` ALL GREEN. Berhenti di gerbang Fase 9.
- 2026-12-15: **Fase 8 berhenti di gerbang (campuran dipertahankan).**
  Seleksi ekstraksi per halaman (`read_pdf_mixed`, kini jalur sync;
  `CHUNKER_VERSION=3`): halaman dengan rasio token numerik ≥ ambang pada
  teks plain memakai plain, lainnya kolom koordinat. Sweep BM25
  (sync ulang per ambang): 0,15 → 0,375/0,268 (11.713 chunk); **0,12 →
  0,375/0,292** (11.893); 0,08 → 0,375/0,286 (12.129); kolom-murni
  Fase 7: 0,250/0,233. Diadopsi **0,12**. Dense pada 0,12 (3.897 vektor
  baru, 5m44s): recall@3 tetap 0,250, MRR 0,214→**0,297**. **Gerbang
  0,50 tidak tercapai** — berhenti di gerbang seperti referensi D35,
  numerik diteruskan ke jalur XBRL Fase 9. Campuran dipertahankan
  (dominan di kedua metode), konteks tetap BM25, threshold abstain
  dikalibrasi ulang (0,5384; 0,2457) → **0,3921**. `ensure_vectors` kini
  memangkas vektor id basi dari cache (terbukti live: 14.968→11.893
  tepat, tersimpan). Tes baru: rasio numerik, ekstraksi campuran,
  prune offline. `verify.sh` ALL GREEN. Berhenti di gerbang Fase 8.
- 2026-12-15: **Fase 7 berhenti di gerbang (0,50 tidak tercapai).**
  Perubahan yang diuji: judul sampul kini nama perusahaan (`PT … Tbk`,
  dipotong tepat setelah “Tbk”) — `extract_title` v2 + `CHUNKER_VERSION
  1→2` + `PREFIX_VERSION 1→2` (cache vektor lama invalid per tanda tangan
  D19, dibangun ulang dengan warning). Ukur ulang pada chunk yang sama
  (11.071): BM25 recall@3 tetap **0,250**, MRR 0,126→**0,233** (Q8
  165→rank 11, Q2 359→48, Q5→1); dense recall@3 0,125→**0,250**, MRR
  0,054→**0,214** (Q2→3, Q4→5). Keduanya membaik jauh tetapi **di bawah
  gerbang 0,50** — fase dinyatakan berhenti di gerbangnya seperti
  referensi D33/D34, bukan ditutup diam-diam. Putusan (D64): judul
  perusahaan **dipertahankan** (kedua metode naik); konteks jawaban
  tetap BM25 (MRR tertinggi 0,233 vs 0,214 — alasan historis D34
  beralih ke dense tidak berlaku di pengukuran ini); threshold abstain
  dikalibrasi ulang untuk distribusi prefix-v2: midpoint (positif
  terlemah 0,5878, Q7 0,2457) = **0,4167**. Dimensi chunk 1200→500 tidak
  diulang (chunker kita sudah 500 sejak Fase 2). Flag baru:
  `ingest --no-embed` (sync saja) dan `ask --eval --bm25-only`.
  Embedding ulang penuh 11m52s. `verify.sh` ALL GREEN. Berhenti di
  gerbang Fase 7.
- 2026-12-15: **Fase 6 selesai.** Manifest `index_cache/chunks.json`
  (D31): per dokumen `doc_id` (path relatif berakar korpus, rekursif),
  hash isi FNV-1a, `chunker_version=1`, `error: Option` sebagai penanda
  Failed terisolasi, dan chunk tersimpan (`Chunk` kini serde). `ingest`
  kini **sync dulu** — baru/berubah (hash/versi beda) diproses ulang,
  tak berubah dipakai ulang, terhapus dibuang, korup jadi Failed tanpa
  menggagalkan korpus — lalu meng-embed yang belum punya vektor.
  `ask`/`--retrieve-only`/`--eval` read-only (D40): chunk dimuat dari
  manifest, himpunan terindeks wajib sama dengan PDF di `--dir` dan hash
  cocok; tak cocok ⇒ gagal-tertutup “run ingest first” (isolasi lengkap
  kedua jalur adalah D46/D47 pasca-Fase 9). Smoke live: sync pertama
  8 baru/11.071 chunk (49 dtk), sync kedua **8 dipakai ulang dalam 6 dtk,
  0 vektor baru**; `--eval` dari manifest identik angkanya (BM25 0,250,
  dense 0,125, threshold 0,3759) dalam 10 dtk; `--dir` kosong ditolak.
  Tes lifecycle sync (tambah/reuse/rusak-terisolasi/hapus) hijau.
  Soal gerbang kualitas chunker di roadmap: angka era itu (≥0,90)
  terukur pada korpus pra-D32; pada korpus IDX kini BM25 tetap 0,250 —
  itu wilayah Fase 7, bukan cacat sync. `verify.sh` ALL GREEN.
  Berhenti di gerbang Fase 6.
- 2026-12-15: **Fase 5 selesai sebagai audit (eksekusi ulang).** Eksperimen
  baru pada korpus IDX kini (angka era pra-D32 di `docs/08` tidak dipakai):
  scratch di luar repo dengan `rig-fastembed =0.47.2` meng-embed 11.071
  chunk yang sama (diekspor lewat flag baru `ingest --dump-chunks-json`)
  memakai MultilingualE5Small lokal 384d — **recall@3 0,000 / MRR 0,007**
  vs NVIDIA remote 0,125/0,054 dan BM25 0,250/0,126; embed penuh 264 dtk
  (42 teks/dtk) vs 12m22s remote bertimer limiter, skor cosine lokal
  terkompresi 0,89–0,93. Unduhan model 465 MB ke `.fastembed_cache/` cwd
  (sudah dibuang) + biner ONNX saat build. `rig-candle 0.47.2`
  diverifikasi ulang dari source hasil fetch: API generasi/completion,
  bukan embedding. Putusan (D63, addendum `docs/08` seksi 5): lokal bukan
  dependensi proyek sama sekali sampai kebutuhan offline muncul; gerbang
  fine-tuning D25 tetap tidak terpicu (kegagalan numerik/eksak, bukan
  mismatch bahasa; golden dilarang masuk latih); deploy web tetap ditunda
  (syarat D26 belum terpenuhi). Perubahan kode produksi hanya flag ekspor
  `--dump-chunks-json`. Berhenti di gerbang Fase 5.
- 2026-12-15: **Fase 4 selesai.** `ask` penuh: embed query → skor dense
  terbaik < **0,3759** (kalibrasi Fase 3) ⇒ `Tidak ada di dokumen.` tanpa
  memanggil chat; selain itu konteks = 4 chunk BM25 teratas (D28), prompt
  bernomor berprovenans + preamble hanya-dari-konteks/anti-spekulasi-angka.
  Agent Rig terverifikasi `rig-scout` (fitur facade `agent` ditambah,
  `AgentBuilder::new(client.chat(model)).preamble(…).build()` sinkron,
  `agent.prompt(…).await.output()`, `.chat()` bukan `.completion()` per
  D10; D62). Retry chat maks. 3× backoff linear 2s/4s (D52). Sitasi
  deterministik dicetak kode dari metadata (D14), dipersempit ke chunk
  pemuat figur ≥6 digit yang dikutip jawaban dengan fallback semua konteks
  tak-pernah-nol (D52); bila model sendiri abstain, `Sumber:` tidak
  dicetak. Smoke live: Q7 negatif ⇒ abstain di gerbang dalam 51 dtk tanpa
  LLM; Q5 positif ⇒ jawaban + `Sumber:` (TLKM hal. 98/2/4). Catatan
  operasional: endpoint chat NVIDIA sempat 504 beruntun (3 percobaan ≈16
  mnt gagal, percobaan berikutnya berhasil; tes live chat 553 dtk) —
  retry existing adalah mitigasi resminya, bukan cacat jalur kode.
  Soal numerik spesifik (Q1–Q4) tetap lemah di Fase 4 — jalur XBRL adalah
  Fase 9, sesuai roadmap. `verify.sh` ALL GREEN. Berhenti di gerbang Fase 4.
- 2026-12-15: **Fase 3 selesai.** Live dense dengan `NVIDIA_API_KEY` user
  (`.env` mode 600) setelah dua perbaikan berakar-bukti (D61): (1) fitur
  facade Rig ditambah `rustls` — tanpa TLS stack `rig-reqwest` berfitur
  kosong dan semua HTTPS gagal di pengiriman (bukti: curl 200 vs
  `cargo tree` features kosong); (2) middleware `InjectInputType`
  (`HttpMiddleware::before_request_body`, terverifikasi `rig-scout`):
  menyuntik `input_type` pada body JSON `/embeddings`, instance terpisah
  `passage` (dokumen) dan `query` (`embed_text`). Tes live satu teks lulus
  (dim 2048, D9) sebelum embedding korpus penuh: **11.071 vektor baru
  dalam 12m22s** (346 batch × limiter 2 dtk, D24), cache
  `index_cache/vectors.json` tanda tangan `nvidia/nemotron-3.5-embed-1b|1|2048`
  (285 MB JSON — biaya format teks; store biner SQLite adalah D41).
  Tabel perbandingan di `ask --eval`: **BM25 recall@3 0,250 / MRR 0,126**
  vs **dense recall@3 0,125 / MRR 0,054** — dense mentah lebih lemah
  (selaras angka kanonis historis D42), jadi hybrid **tidak** diambil pada
  gerbang ini; kandidat konteks Fase 4 = BM25 dengan gerbang abstain dense.
  Kalibrasi abstain terukur: positif terlemah **0,5039** (skor dense terbaik
  pasca-ranking per soal positif) vs negatif Q7 **0,2479** → **threshold
  0,3759** (angka ini yang dihardcode Fase 4 awal; kalibrasi ulang historis
  D48 menghasilkan 0,37 pada pipeline akhir). `ask --retrieve-only` mencetak
  top-5 dense + skor + `file hal. N` + section. 26 tes lulus + 1 live-test
  ter-ignore yang sudah pernah hijau manual, `verify.sh` ALL GREEN
  (termasuk perbaikan bug skripnya sendiri: cek berkas-644 kini
  mengecualikan `.env` yang memang wajib 600). Berhenti di gerbang Fase 3.
- 2026-12-15: **Fase 3 berjalan (belum selesai).** (1) Baseline BM25 dulu
  (urutan roadmap langkah 5): `src/retrieval.rs` tokenizer D23/D42
  (lowercase Unicode, token alfanumerik maksimal, pemisah ribuan `.`/`,`
  antar-digit tetap satu token, tanpa stopword/stemming) + BM25 Okapi
  k1=1,2/b=0,75 atas `embedded_text()` dengan boost token section ×3 total;
  `src/eval.rs` golden 9 soal `docs/05` + hit = file cocok & needle di teks
  embed ternormalisasi. Terukur pada 11.071 chunk: **recall@3 0,250,
  MRR 0,126** (Q5 rank 3, Q6 rank 2, Q9 rank 6; Q1 1226, Q2 359, Q3 1434,
  Q4 5966, Q8 165 — angka numerik memang lemah di BM25, konsisten
  jebakan `docs/02` #2). (2) Jalur dense di `src/rag.rs` dari API terverifikasi
  `rig-scout` pada source terpin (dicek ulang manual): client
  `OpenAIConfig::new(key).with_base_url(...).client().embedding(model, None)`
  + `EmbeddingsBuilder::documents(...).build().await`, query via
  `model.embed_text(...)`, return `Vec<f64>` per teks, tanpa fitur facade
  selain `reqwest` yang sudah aktif; `tokio` ditambah untuk runtime.
  Batch embedding buatan sendiri 32/request + limiter 2 detik antar-request
  (D24); cache `index_cache/vectors.json` divalidasi tanda tangan
  `{model}|{prefix_version=1}|{dim}` (D19) — basi/mismatch dibangun ulang
  dengan warning; cosine exact brute-force; kalibrasi abstain = midpoint
  (positif terlemah, negatif Q7). `ingest` kini meng-embed korpus (manifest
  tetap Fase 6), `ask --retrieve-only` mencetak top-5 dense + skor + sumber,
  `ask --eval` menambah tabel dense + kalibrasi bila kunci ada.
  **Penghalang live:** `NVIDIA_API_KEY` tidak ada di host (env maupun
  `.env`) dan arsip cadangan tidak memuat vektor — pengukuran dense +
  threshold angka belum bisa dihasilkan; tes live ditandai `#[ignore]`
  (dimensi 2048 per D9). Perilaku tanpa kunci terverifikasi: `--eval`
  tetap mencetak BM25 lalu `dense: pending — …`, `--retrieve-only` gagal
  dengan pesan konteks yang jelas. 24 tes lulus + 1 ignored, `verify.sh`
  ALL GREEN. **Lanjut Fase 3 butuh:** user menaruh `NVIDIA_API_KEY` di
  `.env` (mode 600) atau environment; embedding korpus pertama ±346 request
  × limiter 2 dtk ≈ 12 menit (D24) — jalankan `cargo run -- ingest` sekali,
  lalu `ask --eval` untuk tabel lengkap + kalibrasi.
- 2026-12-15: **Fase 2 selesai.** Chunker generik di `src/ingest.rs`:
  `Chunk{chunk_id, doc_id, title, file, page, section, text}` sesuai kontrak
  `docs/01`; packing baris ≤500 char (`MAX_CHARS`, D33) dengan flush di
  heading terdeteksi (≥70% huruf kapital, ≤80 char, tanpa tanda akhir
  kalimat — heading menjadi `section` berjalan) dan di akhir halaman;
  baris >500 char dipecah per 500 char; baris heading letter-tracked
  digabung kembali dulu (`join_spaced_letters`, jebakan `docs/02` #1);
  fallback jendela geser 500/overlap-100 bila struktur halaman gagal
  menghasilkan chunk. Judul sampul: preferensi baris "Laporan Keuangan"
  di halaman 1 (surat pengantar sering mulai dari "Nomor Surat…"), lalu
  baris panjang pertama, lalu nama file. `chunk_id` FNV-1a atas
  `(doc_id, page, section, indeks kemunculan, text)` hex 16 char (D19) —
  eksplisit, bukan `DefaultHasher`. `Chunk::embedded_text()` = prefix
  `[doc_id | title | section|-] text` (kontrak `docs/01`, D4). CLI:
  `ingest --dump-chunks` mencetak ringkasan per dokumen + contoh chunk
  pertama (id, halaman, file, awalan teks embed) — total terukur
  **11.071 chunk** dari 8 dokumen (versi chunker awal; jumlah rujukan
  ±9.853 adalah hasil chunker D31 yang lebih lanjut, diukur ulang di
  Fase 6). Tes (14 passed): fakta emas Q1–Q4/Q6/Q8/Q9 berada di chunk
  dengan `doc_id`/`file`/`page` benar vs halaman ekstraksi kolomnya;
  seluruh korpus ter-chunk ≤500 char dengan `chunk_id` unik & stabil;
  unit heading/packing/section/fallback/judul. `verify.sh` ALL GREEN.
  Berhenti di gerbang Fase 2.
- 2026-12-15: **Fase 1 selesai.** Benchmark dua crate pada 3 file korpus vs
  oracle `pdftotext -layout` (scratch di luar repo, sudah dibuang; `lopdf`
  tidak masuk `Cargo.toml` proyek): recall kata pdf-extract 0,999–1,000 dan
  needle ketemu di 3/3 file vs lopdf 0,936–0,941 dan **0 kata pada GOTO** —
  mengkonfirmasi `pdf-extract =0.12.1` (D8/D20, ditegaskan di D60).
  `src/ingest.rs`: `PageText{page,text}`; `read_pdf` (plain per halaman via
  `extract_text_by_pages`) dan `read_pdf_columns` (OutputDev kustom:
  glyph+koordinat → gutter kosong terlebar di tengah halaman → kolom kiri
  lalu kanan; renderer murni terpisah). `ingest --dump <PATH> [--columns]`
  mencetak `--- halaman N ---` per halaman. Dependensi baru: `anyhow`,
  `pdf-extract`, `euclid` type-only (D60). `clippy.toml` ditambah
  `allow-expect-in-tests` (D15: izinkan di test berlaku unwrap+expect).
  Tes (6 passed): semua 8 PDF korpus terbaca tanpa panic, nomor halaman
  berurutan 1-based (smoke: BBCA_FinancialStatement 72 halaman = `pdfinfo`),
  7 fakta emas Q1–Q4/Q6/Q8/Q9 (`docs/05-eval.md`) ada di teks ekstraksi
  ternormalisasi-spasi (D17/D21), renderer kolom sintetis tidak interleaved,
  ekstraksi kolom sampel korpus >1000 kata. Seleksi per halaman untuk
  halaman tabel (D35) adalah pekerjaan Fase 8 — dua mode ekstraksi kini
  sudah tersedia sebagai prasyaratnya. `verify.sh` ALL GREEN. Berhenti di
  gerbang Fase 1.
- 2026-12-15: **Fase 0 selesai.** `cargo init` (`idx-rag`); `rig = "=0.47.2"`
  dengan `default-features = false` + fitur minimal `reqwest` (dipilih
  `rig-scout` dari source terpin: satu-satunya fitur yang membuka konstruktor
  `OpenAI::new`/`client()` tanpa menyeret binary coding-agent `cli`, D15 —
  TLS stack ditunda ke fase yang benar-benar mengirim HTTPS); `clap` derive
  untuk subcommand kosong `ingest`/`ask`; `serde_json/float_roundtrip` (D15);
  lint `unwrap_used`/`expect_used = deny` + `clippy.toml: allow-unwrap-in-tests`;
  contoh Rig dari doc-test terpin (`OpenAI::new("key").embedding(...)`,
  `rig-core-0.47.2/.../wire/modality.rs`) dikompilasi & lulus sebagai tes
  unit offline tanpa jaringan; `scripts/verify.sh` (permissions D43 → fmt →
  clippy → test → build → angka kanonis → korpus) dan `scripts/check_corpus.sh`
  (D18) dibuat; izin pohon diselaraskan ke D43 (dir 755, berkas 644,
  `scripts/*.sh` 755). Korpus default + `rust-toolchain.toml` (1.99.0)
  dipulihkan **data-saja** dari arsip cadangan host
  `/data/home/idx-rag-code-data.tar.gz` — tidak ada kode dari arsip itu dipakai.
  `verify.sh` ALL GREEN, smoke-test `ingest`/`ask` mencetak stub Fase 0.
  Berhenti di gerbang Fase 0.
- 2026-12-15: Reset `PROGRESS.md` ditegaskan sebagai titik mulai dari 0
  sebelum roadmap eksekusi ditampilkan; tidak ada fase yang ditandai
  selesai di checkout ini.
- Penataan ulang: roadmap `09` dilebur ke `04`; `docs/` dinomori ulang
  tanpa celah (06–10); `AGENTS.md`/`PROGRESS.md`/`README.md` dibuat baru
  sebagai titik mulai dari 0. Keputusan: D55/D56 di `docs/DECISIONS.md`.
- Agents & skills dibangun ulang ramping (3 agents, 4 commands, 5 skills
  satu-berkas). Keputusan: D57 di `docs/DECISIONS.md`.
- Plugin Superpowers dinyatakan di `opencode.json` (tetap plugin, bukan
  skills lokal); terverifikasi `opencode plugin check`. Keputusan: D58.
- Plugin Superpowers dikunci ke commit eksak terverifikasi D58 di
  `opencode.json`. Keputusan: D59 di `docs/DECISIONS.md`.
- Audit konsistensi dokumen & file agen, dua putaran penuh (S1–S9, B1–B3,
  R1–R7, T1–T4): rentang & kategorisasi `DECISIONS.md`, pengecualian
  `benches/perf.rs` (D51), banner status dua-lapis, penomoran judul
  `docs/06`–`10`, definisi F-series, delegasi SOP ke skill `satu-fase`,
  tabel "Angka kanonis kini" + aturan presedensi + pemeriksaan reviewer,
  pemangkasan tautan di `docs/09`, label era & pengukuran ulang host
  2026-12-15 di `docs/07`–`08`, `.gitignore` akar, dan penanda
  status-rujukan di kepala `docs/00`, `01`, `03`, `06`.
