# 02. Korpus (IDX Financial Statements — sampel)

Korpus default sejak D32 (2026-12-09) adalah sampel dataset publik
**Azzindani/IDX_Financial_Statements** (CC BY 4.0) di
`data/IDX_Financial_Statements/`:

- 8 PDF laporan keuangan triwulan I 2025 dari emiten BBCA, GOTO, dan TLKM,
  ditambah 3 file `*_Instance.zip` XBRL emiten yang sama (Fase 9/D37),
  dipilih per-file dari `Financial_Statement_2025_Q2.zip` milik dataset
  (total dataset 128 GB; host hanya punya ±5 GB bebas sehingga hanya sampel
  ini yang diunduh — lihat `docs/10-xbrl-spike.md` untuk caranya).
- Satu surat pengantar GOTO tanpa text layer dibuang dari sampel; dataset
  penuh tersedia di
  https://huggingface-proxy.pages.dev/datasets/Azzindani/IDX_Financial_Statements
- Total terindeks: ±9.853 chunk generik (terukur saat ingest sesi audit).

## Struktur tiap dokumen
- Laporan posisi keuangan, laba rugi, arus kas, dan catatan atas laporan —
  **bilingual** Indonesia/Inggris berdampingan dalam satu halaman.
- Tabel angka multi-kolom (akun, catatan, periode berjalan, periode
  sebelumnya, padanan Inggris) — nilai dalam jutaan/miliaran rupiah.
- 60–230 halaman per dokumen.

## Jebakan terukur
1. **Dua kolom bilingual:** ekstraksi polos mencampur kolom; ekstraksi
   kolom generik (D31) membantu, tetapi heading dengan letter-tracking
   tiba sebagai fragmen satu huruf per huruf — digabung kembali saat render
   (`column_grouped_text`).
2. **Pertanyaan numerik sulit di-retrieval PDF:** token tanggal/angka
   mendominasi BM25 dan nama perusahaan absen dari prefix judul — BM25
   mentah recall@3 0,375 pada golden IDX. Karena itu pertanyaan numerik
   terpetakan dijawab dari XBRL (D37), bukan dari retrieval PDF.
3. **Sebagian file dataset adalah surat pengantar/checklist kecil** — sampah
   ringan yang ikut ter-chunk; kurasi korpus manual tetap berguna.
4. Angka ribuan Indonesia (titik) vs Inggris (koma) muncul berdampingan;
   pencocokan needle golden menormalkan spasi saja.

## Riwayat korpus (arsip)
Korpus awal proyek (15 dokumen, dihapus permanen atas perintah user pada
D32) digantikan chunker generik D31 lalu dataset IDX D32. Fakta ekstraksi
era itu tercatat historis di `DECISIONS.md` (D1–D31) dan `docs/09-study-notes.md`.
Direktori di bawah `data/` bersifat read-only bagi agen.
