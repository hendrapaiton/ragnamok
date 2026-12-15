# IDX-RAG

CLI RAG kecil berbasis Rust + Rig untuk menjawab pertanyaan tentang koleksi
PDF ber-text-layer — bawaan: sampel laporan keuangan IDX di
`data/IDX_Financial_Statements/` (korpus lain lewat `--dir`). Setiap
jawaban menyebut sumbernya (dokumen, halaman); pertanyaan numerik
terpetakan dijawab deterministik dari instance XBRL tanpa LLM.

Proyek ini sekaligus wahana belajar menjadi kontributor Rig: satu fase per
sesi, API Rig selalu diverifikasi dari source versi terpin, dan gerbang
`scripts/verify.sh` harus hijau sebelum fase dinyatakan selesai.

## Mulai dari 0
1. Baca `AGENTS.md` (aturan agen + checklist Fase 0), lalu `PROGRESS.md`
   (status) dan `docs/04-roadmap.md` (satu-satunya roadmap).
2. Prasyarat: Rust (toolchain terpin di `rust-toolchain.toml`),
   `poppler-utils`, `git init`, dan korpus di `data/IDX_Financial_Statements/`.
3. Fase 0: `cargo init` di folder ini, pin `rig = "=0.47.2"`
   (`default-features = false`), verifikasi API lewat subagen `rig-scout`.
4. Jalankan `scripts/verify.sh`; berhenti dan minta OK sebelum Fase 1.

## Perintah utama (setelah Fase 4+)
```
scripts/verify.sh                 # permissions, fmt, clippy, test, build, corpus
cargo run -- ingest               # sync manifest + embed korpus default
cargo run -- ask "<pertanyaan>"   # jawab dari index (tidak sync, D40)
cargo run -- ask --eval           # metrik golden/holdout per metode
```

## Peta dokumen (`docs/`, urut baca)
00 gambaran umum · 01 arsitektur · 02 korpus · 03 catatan Rig ·
04 roadmap (kriteria + urutan eksekusi) · 05 evaluasi ·
06 model NVIDIA & anggaran RPM · 07 sumber daya host ·
08 audit Fase 5 · 09 catatan belajar · 10 spike XBRL · `DECISIONS.md` (log D1–D59)

File pendukung agen AI ada di `AGENTS.md` (aturan utama) dan `.opencode/`
(agents: `rig-scout`, `reviewer`, `tutor`; commands: `next`, `phase-done`,
`verify`, `explain`; skills opsional).
