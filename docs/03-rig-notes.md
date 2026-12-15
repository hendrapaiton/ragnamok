# 03. Bekerja dengan Rig dengan aman

> Status rujukan: isi dokumen ini menggambarkan keadaan akhir proyek
> (perilaku sistem sampai D52; keputusan sampai D59) — posisi kini di
> checkout ini ditentukan `PROGRESS.md`.

Rig adalah library Rust untuk aplikasi LLM. Repo utama:
`0xPlaygrounds/rig`. Dokumentasi: docs.rig.rs.

## Peringatan
API Rig berubah cepat antar versi (path modul, builder, pola client).
Artikel, blog, dan ingatan model bisa usang — jangan menulis API dari ingatan.

## Prosedur wajib
1. Pilih satu versi stabil, **kunci eksak** di `Cargo.toml`
   (`rig = "=0.47.2"`, D7), dan catat di `DECISIONS.md`.
2. `cargo fetch`, lalu baca sumber nyata di
   `~/.cargo/registry/src/*/rig-core-0.47.2/` (dan crate tetangganya:
   `rig`, `rig-agent`, dst.) — terutama doc-test-nya (terkompilasi dan teruji,
   sumber paling aman).
   Catatan: folder `examples/` **tidak ikut** paket crates.io (field
   `include` hanya `/src/**`, terverifikasi 0.47.2). Untuk contoh alur
   lengkap, clone repo Rig dan checkout rilis yang cocok dengan versi terpin.
3. Salin **pola** dari doc-test/`examples/` versi yang sama.
4. Jika contoh tidak ada untuk kebutuhanmu, catat temuannya dan tanyakan ke
   user sebelum menebak. Subagen `rig-scout` khusus untuk pekerjaan ini.

## Konsep Rig yang dipakai proyek ini (verifikasi pada versi terpin)
- Model embedding dibuat dari client provider; `EmbeddingsBuilder`
  menghitung embedding untuk kumpulan dokumen.
- `Agent` + `.chat()` (bukan `.completion()`): jawaban dari konteks yang
  diberikan kode (D10/D42). `dynamic_context` tidak dipakai jalur produksi.
- Vector store: sejak D41 produksi memakai store SQLite + sqlite-vec sendiri
  (`src/store.rs`) di belakang antarmuka yang sama; `InMemoryVectorStore`
  hanya historis Fase 3–4.
- Dokumen yang di-embed memenuhi kontrak `Embed` pada versi terpin.

## Struktur crate pada 0.47.2 (terverifikasi)
Facade `rig` me-re-export `rig_core`; ada pula `rig-agent`, `rig-candle`,
`rig-fastembed`. Fitur default `rig` berat (`agent, derive, reqwest, rustls,
cli` — `cli` membangun binary coding-agent `rig`), jadi proyek memakai
**`default-features = false`** + fitur seperlunya (D15).

## Provider
- NVIDIA API (OpenAI-compatible) lewat provider OpenAI Rig: client dari
  `OpenAIConfig` dengan base URL `https://integrate.api.nvidia.com/v1`, key
  dari env `NVIDIA_API_KEY`. Untuk endpoint compatible gunakan `.chat(model)`,
  bukan `.completion(model)` (route default `/responses` tidak didukung).
- Embedding: `nvidia/nemotron-3.5-embed-1b`, dimensi 2048 (D9). Model ini
  asymmetric dan mewajibkan `input_type` (`passage`/`query`) yang tidak
  dikirim dialek OpenAI Rig — diselesaikan dengan transport wrapper
  `InputTypeTransport` di `rag.rs`; draft issue upstream disiapkan
  terpisah dari repo ini (tidak disimpan sebagai berkas di repo).
- Chat: `z-ai/glm-5.3-flash` (D49; model sebelumnya berstatus DEGRADED di
  provider). Nama model bisa dioverride lewat env `NVIDIA_CHAT_MODEL`.
- Anggaran: batas keras provider 40 RPM, operasional **30 RPM** lewat satu
  rate limiter 2 detik; embedding korpus per irisan 32 teks/request (D24).
- Alternatif lokal yang tetap didukung Rig: Ollama — dipakai lagi bila
  kebijakan data berubah (D3).

## Kebiasaan baik
- Cetak jumlah chunk, dimensi vektor, dan skor kemiripan saat debugging.
- Jangan memanggil API berbayar dari tes otomatis. Tes yang butuh model
  ditandai `#[ignore]` dan dijalankan manual secara proporsional.
