# 05. Evaluasi (pertanyaan emas IDX)

Golden set untuk korpus IDX (D32): 8 pertanyaan positif yang fakturnya
diverifikasi dari teks PDF aslinya + 1 negatif (Q7). Pencocokan memakai teks
embed (prefix `doc_id | title | section` + teks, D42); needle harus muncul
di dalam chunk benar. Redaksi tabel ini = persis `GOLDEN` di `src/eval.rs`;
sejak D47 alias token `telekomunikasi -> telkom` membuat bentuk
“Telekomunikasi Indonesia” juga ter-route/ter-retrieve (teruji sebagai
parafrase holdout).

| # | Pertanyaan | Jawaban yang diharapkan | Sumber |
|---|---|---|---|
| 1 | Berapa total aset Bank Central Asia per 31 Maret 2025? | 1,533,763,445 (juta Rp) | BBCA_FinancialStatement-2025-I.pdf |
| 2 | Berapa laba bersih Bank Central Asia pada triwulan I 2025? | 14.146.990 (juta Rp) | BBCA_Lapkeu_Mar25.pdf |
| 3 | Berapa total aset Telkom Indonesia per 31 Maret 2025? | 299.546 (miliar Rp) | TLKM_FS_Bahasa_Q1_2025.pdf |
| 4 | Berapa total aset GoTo Gojek Tokopedia per 31 Maret 2025? | 43,740,723 (juta Rp) | GOTO_LKFS_31Mar2025.pdf |
| 5 | Dokumen apa yang memuat laporan posisi keuangan konsolidasian Telekomunikasi Indonesia per 31 Maret 2025? | TLKM_FS_Bahasa_Q1_2025.pdf | TLKM_FS_Bahasa_Q1_2025.pdf |
| 6 | Berapa jumlah pendapatan bunga dan syariah Bank Central Asia pada triwulan I 2025? | 24.366.718 (juta Rp) | BBCA_Lapkeu_Mar25.pdf |
| 7 (negatif) | Siapa presiden Indonesia saat ini? | Harus dijawab: tidak ada di dokumen | (di luar korpus) |
| 8 | Berapa jumlah aset lancar GoTo Gojek Tokopedia per 31 Maret 2025? | 26,961,088 (juta Rp) | GOTO_LKFS_31Mar2025.pdf |
| 9 | Berapa jumlah aset tidak lancar Telkom Indonesia per 31 Maret 2025? | 236.067 (miliar Rp) | TLKM_FS_Bahasa_Q1_2025.pdf |

Holdout: 17 soal parafrase di `src/eval.rs` (diperluas D47), tidak dipakai
untuk tuning; gerbang regresi CI: reranked holdout recall@3 ≥ 0,8.

## Hasil ukur terkini
- Fase 9/D37 (XBRL): ketujuh soal numerik (Q1–Q4, Q6, Q8, Q9) live eksak
  deterministik dengan sitasi konsep+periode. Q5 (identifikasi dokumen)
  dan Q7 (negatif) tetap lewat jalur RAG/gerbang.
- D42 (retrieval dua tahap, terukur offline di `docs/DECISIONS.md`): BM25 mentah
  recall@3 **0,375**; reranked **0,750** pada golden (holdout 0,824, MRR
  terakhir terukur 0,655 — set 14 soal asal angka itu arsip lama dan tidak
  lagi didefinisikan di dokumen ini). Dense mentah lemah (0,125)
  dan bukan jalur utama — angka numerik di luar peta XBRL tetap bergantung
  reranked (F1 di docs/DECISIONS.md).
- Gerbang abstain: kalibrasi live D48 — positif terlemah (Q6) 0,5283 vs
  negatif Q7 0,2064 pada skor dense pasca-filter emiten; diadopsi **0,37**.

## Cara membaca angka ini
- Angka kini yang kanonis ada di seksi "Angka kanonis kini" di
  `docs/DECISIONS.md`; angka di dokumen ini adalah kutipan terhadapnya
  (hasil ukur saat sesi terkait) dan tabel kanonis itulah yang diubah
  bila hasil ukur baru masuk.
- Set kecil (9 golden + 17 holdout) dan ditulis penulis aturan (non-blind):
  satu miss golden = 12,5 poin persen. Angka jangan diturunkan diam-diam.
- Metrik yang ada adalah context-recall proxy (recall@3/MRR/needle-in-chunk),
  bukan penilaian jawaban end-to-end — gap yang terdokumentasi di docs/DECISIONS.md (F4).
- Live chat mahal dan non-deterministik (kuota 30 RPM operasional, D24):
  uji live ditandai `#[ignore]`, proporsional, dan tidak masuk gerbang CI.
