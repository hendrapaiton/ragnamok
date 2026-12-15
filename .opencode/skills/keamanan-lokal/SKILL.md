---
name: keamanan-lokal
description: Review keamanan lokal untuk CLI ini — secret/API key, permission berkas, isolasi korpus --dir, parsing PDF/ZIP tak tepercaya, dan kebocoran lewat log/Debug. Pakai untuk audit keamanan, pertanyaan keamanan, atau sebelum rilis/berbagi artefak.
---

# Keamanan

Periksa dengan bukti dari kode/permission nyata, laporkan per temuan
dengan severity dan cara reproduksi singkat:

1. **Secret**: API key hanya dari env/`.env` (mode 600); tidak pernah
   di-log, tidak masuk `Debug` output config, tidak ter-commit
   (`index_cache/`, `models/`, `.env` di `.gitignore`).
2. **Permission (D43)**: tidak ada entri world-writable; hanya
   `scripts/*.sh` yang executable; gerbang pertama `verify.sh` menegakkannya.
3. **Isolasi korpus**: `--dir` salah/kosong ditolak di kedua jalur
   (RAG `all`, XBRL hash isi — D46/D47), bukan diam-diam membaca korpus lain.
4. **Input tak tepercaya**: PDF korup/zip XBRL tidak boleh panic atau
   menggagalkan seluruh korpus; satu berkas jahat terisolasi sebagai
   `Failed`. Perhatikan ukuran tak berbatas saat mengekstrak arsip.
5. **Output**: sitasi dari metadata kode, bukan generasi model (D14);
   jawaban numerik diformat kode dari fakta terparse, bukan karangan LLM.
