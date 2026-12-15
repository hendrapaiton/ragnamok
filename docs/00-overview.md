# 00. Gambaran umum

> Status rujukan: isi dokumen ini menggambarkan keadaan akhir proyek
> (perilaku sistem sampai D52; keputusan sampai D59) — posisi kini di
> checkout ini ditentukan `PROGRESS.md`.

## Tujuan
CLI RAG kecil berbasis Rust + Rig bernama `idx-rag` yang menjawab pertanyaan
tentang koleksi PDF ber-text-layer. Korpus bawaan sejak D32: sampel laporan
keuangan IDX di `data/IDX_Financial_Statements/`; korpus lain dipilih lewat
`--dir`. Setiap jawaban selalu menyebut sumbernya (dokumen, halaman).

## Tujuan belajar (sama pentingnya dengan tujuan produk)
1. Paham alur RAG end-to-end: ekstraksi, chunking, embedding, ranking,
   pencarian, generasi, dan evaluasi.
2. Paham cara kerja vector store dengan membaca kode Rig pada versi terpin.

## Ruang lingkup kini
- Dua perintah CLI: `ingest` (sync index dari manifest) dan `ask`
  (hanya membaca index; tidak pernah sync — D40).
- Vektor di `index_cache/vectors.db` (SQLite + sqlite-vec, D41), divalidasi
  model/prefix/dimensi setiap dibuka. Manifest korpus
  `index_cache/chunks.json`, cache XBRL `index_cache/xbrl.json`.
- Sitasi dicetak kode dari metadata chunk/instance terpakai, bukan dari LLM
  (D14); presisi sitasi dijaga D52.
- Pertanyaan numerik terpetakan (total aset, aset lancar/tidak lancar,
  laba bersih, pendapatan) dijawab deterministik dari instance XBRL korpus
  tanpa LLM (Fase 9/D37); pertanyaan lain lewat jalur RAG PDF.
- Gerbang abstain skor dense pasca-filter emiten, ambang **0,37** hasil
  kalibrasi live (D48): di bawah ambang, `ask` menjawab “Tidak ada di
  dokumen.” tanpa memanggil model chat.

## Bukan tujuan
- Web UI, autentikasi, multi-user, dan deployment publik untuk MVP. Deploy
  web hanya pertimbangan pasca-MVP di atas core CLI yang sama (D26).
- OCR massal. Fallback OCR selektif (D38) hanya untuk dokumen pendek
  (<10 halaman, <10 kata hasil ekstraksi); PDF tanpa text layer selain itu
  dilewati sebagai `Failed` dengan warning.
- Server vector database eksternal. Store tertanam cukup untuk skala korpus
  kini (~10 ribu chunk), pencarian exact brute-force.
- Fine-tuning sebagai jalur utama (eksperimen terukur pasca-MVP saja, D25).
- Abstraksi “untuk jaga-jaga”: trait baru hanya saat ada dua implementasi nyata.
