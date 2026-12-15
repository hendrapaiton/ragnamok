# 04. Roadmap

Aturan: satu fase per sesi. Fase selesai hanya jika semua kriteria terpenuhi
dan `scripts/verify.sh` hijau. Setelah itu berhenti dan minta OK user.
Dokumen ini satu-satunya roadmap: kriteria resmi per fase sekaligus urutan
kerja eksekusinya (setelah Prasyarat).

> **Status di dokumen ini adalah status rujukan, bukan progres checkout
> ini.** Label *selesai* / *gerbang tidak tercapai* pada tiap fase di bawah
> menggambarkan keadaan akhir yang pernah dicapai proyek (perilaku sistem
> sampai D52; keputusan di `docs/DECISIONS.md` sampai D59) sebelum repo
> ditata ulang untuk mulai dari 0 (D55/D56). Checkout saat ini mulai dari
> Fase 0 dan belum mengerjakan satu pun fase — posisi eksekusi kini selalu
> ditentukan `PROGRESS.md` (kotak centangnya), bukan label di dokumen ini.

## Prasyarat
- `poppler-utils` terpasang (`pdftotext`, `pdffonts`) — gerbang corpus di
  `verify.sh` membutuhkannya.
- Korpus default di `data/IDX_Financial_Statements/` (8 PDF + 3 instance
  XBRL, lihat `02-corpus.md`); korpus lain via `--dir`.
- Toolchain terpin di `rust-toolchain.toml`; `Cargo.lock` di-commit dan
  dipakai verify (`--locked`).

## Urutan eksekusi Fase 0–4 (langkah kerja)
0. **Prasyarat:** poppler terpasang; `git init` agar `Cargo.lock` bisa
   di-commit sejak awal; korpus terverifikasi oleh `check_corpus.sh`.
1. **Scaffold:** `cargo init` di folder proyek (tanpa subfolder baru);
   Rig terpin `=0.47.2` fitur minimal diverifikasi `rig-scout` (D7/D15);
   lint anti-unwrap aktif; satu contoh Rig terkompilasi.
2. **Ekstraksi PDF:** dua crate dibandingkan pada 3 file melawan oracle
   `pdftotext -layout` — kolom tercampur dan urutan tabel dicatat;
   `pdf-extract` dipilih (D8/D20). `ingest --dump` mencetak teks per halaman.
3. **Golden set:** dari dump, pertanyaan per dokumen ditambahkan ke
   `05-eval.md`, masing-masing terverifikasi dari teks aslinya (D17/D21).
4. **Chunking:** chunk per bagian/halaman dengan metadata
   `doc_id`/`title`/`page`/`section`, `chunk_id` hash stabil (D19);
   `ingest --dump-chunks` mencetak ringkasan per dokumen.
5. **Baseline sebelum dense:** BM25 polos (tokenisasi D23) diukur terhadap
   golden set sebagai pembanding (D16) — hybrid hanya diambil bila data
   mendukung.
6. **Embedding + retrieval:** semua chunk di-embed lewat provider Rig,
   cache divalidasi model/prefix/dimensi (D19); `ask --retrieve-only`
   mencetak chunk + skor + sumber. Threshold abstain dikalibrasi dari
   positif vs negatif (Q7) untuk dipakai Fase 4.
7. **Jawaban:** `Agent` menjawab hanya dari konteks; sitasi deterministik
   dari metadata (D14); abstain tanpa LLM bila skor di bawah ambang.
   `ask "<pertanyaan>"` mencetak jawaban + daftar sumber.

## Fase 0: Scaffold — selesai
- `cargo init`, Rig terpin `=0.47.2` dengan **`default-features = false`**
  + fitur seperlunya yang diverifikasi `rig-scout` (D7/D15).
- `serde_json` fitur `float_roundtrip`; lint clippy
  `unwrap_used`/`expect_used = "deny"` + `allow-unwrap-in-tests` (D15).
- Satu contoh Rig dari doc-test versi terpin berhasil dikompilasi.
- `scripts/verify.sh` yang dibuat pada fase ini memuat pemeriksaan
  konsistensi angka terhadap tabel kanonis `docs/DECISIONS.md` ("Angka
  kanonis kini") untuk klaim kini, dengan pengecualian angka historis
  berlabel era/nomor D (aturan presedensi ada di seksi kanonis tersebut).
Kriteria: `cargo build` + `scripts/verify.sh` hijau; `main.rs` punya
subcommand `ingest` dan `ask`.

## Fase 1: PDF ke teks — selesai
- `ingest.rs` membaca satu PDF → `Vec<PageText>` (nomor halaman + teks).
- Minimal dua crate PDF dibandingkan pada 3 file melawan oracle
  `pdftotext -layout`: `pdf-extract` dipilih (D8/D20), ekstraksi plain dan
  per kolom disediakan, seleksi per halaman untuk halaman tabel (D35).
- Golden set dibangun dari teks dump, terverifikasi per fakta (D17/D21).
Kriteria: semua file korpus terbaca tanpa panic; tes memastikan fakta emas
`05-eval.md` ada di teks hasil ekstraksi.

## Fase 2: Chunk + metadata — selesai (digenerikkan lagi di Fase 6)
- Chunker generik: ekstraksi kolom berbasis koordinat, packing baris
  ≤500 char, heading terdeteksi, judul sampul; metadata
  `doc_id`/`title`/`page`/`section`; cadangan jendela geser bila struktur
  gagal terdeteksi.
- `chunk_id` hash stabil FNV-1a atas `(doc_id, page, section, index, text)` (D19).
Kriteria: tes unit memeriksa fakta emas muncul di chunk yang benar dengan
metadata benar; `chunk_id` stabil; `ingest --dump-chunks` mencetak ringkasan.

## Fase 3: Embedding dan retrieval (tanpa LLM) — selesai
- Baseline BM25 polos diukur dulu sebelum dense (D16/D23), tokenisasi murni
  di `retrieval.rs` tanpa dependensi baru.
- Embedding semua chunk lewat provider Rig; cache/index divalidasi
  model+prefix+dimensi saat dimuat — cache basi dibangun ulang (D19).
- `ask --retrieve-only` mencetak top chunk + skor + sumber.
- Threshold abstain dikalibrasi dari golden set (positif vs negatif Q7).
Kriteria: chunk benar masuk top-3 (recall@3) dan MRR dilaporkan; tabel
BM25 vs dense dibandingkan sebelum hybrid diambil.

## Fase 4: Jawaban dengan sitasi — selesai
- `Agent` Rig menjawab hanya dari konteks yang diberikan kode; sitasi
  **deterministik** dicetak dari metadata chunk terpakai, bukan LLM (D14).
- Abstain berbasis skor: di bawah threshold, `ask` menjawab “tidak ada di
  dokumen” tanpa memanggil LLM.
- Sejak D52 sitasi dipersempit ke chunk yang memuat figur yang dikutip
  jawaban (fallback semua chunk terpakai, tidak pernah nol).
Kriteria: pertanyaan di luar korpus dijawab abstain oleh gerbang skor;
setiap sitasi cocok persis dengan metadata sumbernya.

## Fase 5 (stretch): Murni Rust — selesai sebagai audit
- `rig-candle` 0.47.2 adalah completion, bukan embedding; jalur lokal
  opsional via `rig-fastembed` (fitur `local-embed`, default mati) terukur
  kuat pada korpus awal tetapi tidak menjadi jalur produksi (D29, `docs/08-fase5-audit.md`).
- Fine-tuning hanya bila baseline menunjukkan mismatch bahasa domain;
  golden set tidak boleh masuk data latih (D25) — tidak terpicu.
- Deploy web hanya pasca-MVP bila syarat D26 terpenuhi.

## Fase 6: Korpus generik + sync manifest — selesai (D31)
- Satu chunker generik untuk semua PDF ber-text-layer; metadata
  `doc_id`+`title`; sitasi `doc_id, hal. N` (D14 tetap).
- `--dir` memilih korpus (default `data/IDX_Financial_Statements/`).
  *Sejak D40 sync hanya di `ingest`*; `ask` read-only dan menolak `--dir`
  yang belum/salah terindeks.
- Gerbang kualitas chunker generik: BM25 recall@3 ≥ 0,90 pada korpus ukur
  era itu (terukur 0,971; dense 0,912; miss tunggal Q4 tercatat di D31).

## Fase 7: Tuning retrieval korpus IDX — gerbang tidak tercapai (D33/D34)
Judul dari nama perusahaan, chunk 1200→500 char, konteks beralih ke dense:
dense recall@3 0,375, BM25 0,125 — di bawah target 0,50. Fase berhenti di
gerbangnya dan dilanjutkan, bukan ditutup diam-diam.

## Fase 8: Halaman tabel — gerbang tidak tercapai (D35)
Seleksi ekstraksi per halaman via sweep rasio numerik {0,15; 0,12; 0,08},
ambang 0,08 diadopsi: BM25 0,250, dense turun ke 0,250. Diteruskan ke spike
XBRL (D36, `docs/10-xbrl-spike.md`).

## Fase 9: Jalur numerik XBRL — selesai (D37)
Ingest `*_Instance.zip` (`zip` + `quick-xml`), cache `xbrl.json`, router
deterministik perusahaan×konsep×periode; di luar pola → jalur RAG.
Kriteria: ketujuh soal numerik golden live eksak dengan sitasi
instance+konsep+periode — terpenuhi 7/7.

## Pasca-Fase 9 — selesai berurutan (D38–D52)
OCR selektif (D38), rename `idx-rag` (D39), sync hanya di `ingest` (D40),
vector DB SQLite+sqlite-vec (D41), retrieval dua tahap + holdout (D42),
kebijakan permission/ownership (D43), isolasi `--dir` lengkap kedua jalur
(D46/D47), alias “Telekomunikasi→telkom” (D47), ambang abstain 0,37 (D48),
chat model `z-ai/glm-5.3-flash` (D49), benchmark lokal P0/P1 (D50/D51),
resolusi QA sitasi-presisi + retry chat (D52).

## Status kini dan terbuka
Perilaku berjalan mengikuti D38–D52 (detail di `docs/DECISIONS.md`). Terakhir terukur: reranked golden recall@3 0,750 /
holdout 0,824; XBRL 7/7 eksak; `verify.sh` hijau pada sesi QA terakhir.
Terbuka sebagai batasan terdokumentasi, bukan cacat tersembunyi:
set ukur kecil dan non-blind (F5), belum ada gate jawaban end-to-end
otomatis (F4), dense mentah lemah untuk angka di luar peta XBRL (F1).
