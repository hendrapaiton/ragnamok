# PROGRESS — status terkini (baca ini dulu)

Terakhir diperbarui: 2026-12-15 — reset titik mulai dari 0 ditegaskan
kembali: semua kotak centang status fase dan checklist Fase 0 tidak
tercentang; posisi eksekusi mulai dari Fase 0, belum ada fase yang
dikerjakan di checkout ini. (Penataan ulang repo D55/D56, audit
konsistensi dokumen & file agen S1–S9/B1–B3/R1–R7, dan pin eksak plugin
Superpowers D59 tetap tercatat di Log sesi.)

## Status fase

> **Baca status dalam dua lapis — jangan tertukar.**
> - **Posisi kini (checkout ini): mulai dari 0.** Kotak centang di bawah
>   adalah satu-satunya penanda progres eksekusi di checkout ini; saat ini
>   Fase 0 belum dikerjakan.
> - **Status rujukan (`docs/04-roadmap.md`): keadaan akhir yang pernah
>   dicapai proyek** sebelum repo ditata ulang untuk mulai dari 0
>   (D55/D56) — perilaku sistem tercatat sampai D52, keputusan sampai D59.
>   Label *selesai* / *berhenti di gerbang* di `docs/04` dan perilaku jadi
>   yang digambarkan `docs/00`–`docs/10` adalah arsip target rujukan itu,
>   **bukan** tanda bahwa fase terkait sudah dikerjakan di checkout ini.

- [ ] **Fase 0: Scaffold** ← mulai di sini (lihat checklist bawah)
      *(rujukan docs/04: selesai)*
- [ ] Fase 1: PDF ke teks *(rujukan: selesai)*
- [ ] Fase 2: Chunk + metadata *(rujukan: selesai, digenerikkan lagi di Fase 6)*
- [ ] Fase 3: Embedding dan retrieval (tanpa LLM) *(rujukan: selesai)*
- [ ] Fase 4: Jawaban dengan sitasi *(rujukan: selesai)*
- [ ] Fase 5 (stretch): Murni Rust *(rujukan: selesai sebagai audit)*
- [ ] Fase 6: Korpus generik + sync manifest *(rujukan: selesai)*
- [ ] Fase 7: Tuning retrieval korpus IDX *(rujukan: berhenti di gerbang)*
- [ ] Fase 8: Halaman tabel *(rujukan: berhenti di gerbang)*
- [ ] Fase 9: Jalur numerik XBRL *(rujukan: selesai)*

Pasca-Fase 9 (D38–D52) hanya ada di roadmap rujukan *(selesai berurutan)*;
di checkout ini menyusul setelah Fase 9.

Kriteria tiap fase: `docs/04-roadmap.md`. Aturan kerja: `AGENTS.md`.

## Checklist mulai dari 0 (Fase 0)
- [ ] `rustc`/`cargo` tersedia; toolchain terpin (`rust-toolchain.toml`)
- [ ] `poppler-utils` terpasang (`pdftotext`, `pdffonts`)
- [ ] `git init` sudah dilakukan
- [ ] Korpus default ada di `data/IDX_Financial_Statements/` dan
      `scripts/check_corpus.sh` hijau
- [ ] `cargo init` di folder ini (tanpa subfolder baru)
- [ ] `rig = "=0.47.2"` + `default-features = false` di `Cargo.toml`;
      `cargo fetch`; API diverifikasi `rig-scout` dari source registry
- [ ] Dep lints anti-unwrap/anti-expect aktif (D15); `Cargo.lock` ter-commit
- [ ] `main.rs` punya subcommand `ingest` + `ask` (kosong)
- [ ] `scripts/verify.sh` hijau, lalu berhenti dan minta OK user

## Log sesi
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
