---
name: verifikasi-rig
description: Cara aman memakai Rig di repo ini — pin versi eksak, cargo fetch, baca source registry dan doc-test, salin pola, jangan menulis API dari ingatan. Pakai sebelum menulis kode yang memanggil Rig.
---

# Verifikasi API Rig (D7)

Prosedur kanonisnya ada di Hard Rule 2 `AGENTS.md` dan detailnya di
`docs/03-rig-notes.md`; pencarian API pada versi terpin didelegasikan ke
subagen `rig-scout` (prosedurnya di `.opencode/agents/rig-scout.md`).
Skill ini hanya penanda titiknya: **sebelum menulis kode yang memanggil
Rig, verifikasi dulu lewat jalur itu** — jangan menulis API dari ingatan,
blog, atau versi lain. Bila pola yang dibutuhkan tidak ditemukan, catat
temuannya dan tanya user (Hard Rule 2), jangan mengarang nama
modul/trait/builder.
