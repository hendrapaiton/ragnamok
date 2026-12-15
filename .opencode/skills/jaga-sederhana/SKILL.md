---
name: jaga-sederhana
description: Jaga kode tetap kecil dan terbaca — perubahan terkecil yang tuntas, tanpa abstraksi prematur. Pakai saat menulis/memangkas kode, memilih dependensi, atau saat user berkata "ponytail", "be lazy", "yagni", atau mengeluh over-engineering.
---

# Jaga sederhana

Aturan kanonisnya di Hard Rule 3 `AGENTS.md` (file sumber yang diizinkan —
termasuk pengecualian `benches/perf.rs` D51 — dan entri `DECISIONS.md`
untuk dependensi baru) dan aturan anti-abstraksi di `docs/00-overview.md`
(trait/abstraksi baru hanya bila ada dua implementasi nyata). Skill ini
menambahkan dua heuristik penerapan:

- Perubahan terkecil yang benar-benar menyelesaikan tugas; jawaban yang
  dipahami manusia sibuk dalam satu kali baca. Pisahkan fungsi murni agar
  mudah diuji tanpa model/API (prinsip modul di `docs/01-architecture.md`).
- Bila ada jalan yang jauh lebih pendek (hapus kode, pakai std, pakai fitur
  yang sudah ada di Rig), pilih itu dan katakan alasannya satu kalimat.
