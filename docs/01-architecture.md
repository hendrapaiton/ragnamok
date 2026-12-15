# 01. Arsitektur

> Status rujukan: isi dokumen ini menggambarkan keadaan akhir proyek
> (perilaku sistem sampai D52; keputusan sampai D59) — posisi kini di
> checkout ini ditentukan `PROGRESS.md`.

## Alur data
```
sync:  ingest -> pindai *.pdf + *_Instance.zip di korpus -> bandingkan hash dengan
       index_cache/chunks.json + xbrl.json -> parse hanya yang baru/berubah,
       buang yang terhapus -> embedding hanya chunk baru ke vectors.db (D19/D41)
ask:   baca index dari ingest (tanpa sync, D40); pertanyaan -> router XBRL kena?
         ya  -> jawaban deterministik dari kode + sitasi instance+konsep+periode
         tidak -> embed query -> cosine dense terbaik pasca-filter emiten >= 0,37?
           tidak -> "Tidak ada di dokumen." (tanpa LLM)
           ya    -> konteks dua tahap D42 (4 leksikal reranked + dense, total 6) -> Agent Rig
       kode mencetak sitasi dari metadata chunk/instance terpakai (bukan LLM)
```

Catatan: gerbang abstain membaca skor dense terbaik *setelah* filter emiten
(D47) dengan ambang 0,37 dari kalibrasi live D48 (positif terlemah 0,5283
vs negatif Q7 0,2064). Isolasi `--dir`: jalur XBRL menuntut hash isi arsip
sumber cocok dengan cache, jalur RAG menuntut semua dokumen terindeks ada
di `--dir` (D46/D47) — keduanya gagal-tertutup dengan pesan *run ingest first*.

## Modul
| File | Tanggung jawab | Tidak boleh |
|---|---|---|
| `src/main.rs` | parsing CLI (`clap`), orkestrasi `ask`/`eval`, cetak hasil/sitasi | logika bisnis (retrieval, parsing, embedding) |
| `src/ingest.rs` | baca PDF (plain/kolom/OCR selektif D38), chunker generik, buat `Chunk`; parse instance XBRL jadi `XbrlDocument` | tahu soal Rig atau embedding |
| `src/rag.rs` | config env/`.env`, sync manifest + cache XBRL, embedding NVIDIA + dense search, router/format XBRL, agent chat (retry maks. 3×, D52) | membaca PDF mentah |
| `src/store.rs` | vector store SQLite + sqlite-vec (`vectors.db`, D41): validasi tanda tangan model+prefix+dim, upsert, exact cosine search | tahu soal BM25/query tekstual |
| `src/retrieval.rs` | tokenizer, index BM25, reranker leksikal (100 kandidat), filter emiten, `merge_context` dua tahap (D42) | panggil API/model |
| `src/eval.rs` | golden 9 soal + holdout 17 soal, metrik recall@3/MRR | mengubah perilaku retrieval |

## Kontrak data
```rust
pub struct Chunk {
    pub chunk_id: String,       // hash konten stabil FNV-1a (D19)
    pub doc_id: String,         // path relatif dari akar korpus
    pub title: String,          // judul sampul atau nama file
    pub file: String,           // nama file asli
    pub page: u32,              // 1-based
    pub section: Option<String>,// heading terdeteksi yang berlaku
    pub text: String,           // teks asli chunk
}
```
Teks yang di-embed = `embedded_text()`:
`format!("[{doc_id} | {title} | {section|-}] {text}")` — prefix v3 memuat
nama bagian (D42). Prefix wajib: potongan teks sendirian tidak menyebut
dokumennya. Versi format ada di `PREFIX_VERSION` (`rag.rs`).

Chunking generik (D31): ekstraksi kolom berbasis koordinat untuk semua PDF,
lalu packing baris ≤500 karakter (`MAX_CHARS`, D33) dengan flush di heading
terdeteksi; nomor/pengesah dokumen kini ditemukan dari teks halaman header
apa adanya (ikut ter-chunk sebagai teks biasa).

`chunk_id` (D19): hash deterministik dan stabil antar run atas
`(doc_id, page, section, index kemunculan, text)` — FNV-1a eksplisit
(`stable_hash_hex`), bukan `DefaultHasher` yang tidak dijamin stabil lintas
versi compiler.

Vektor produksi di `index_cache/vectors.db` (D41, milik `store.rs`). Tabel
bertanda tangan `"{model}|{prefix_version}|{dim}"`: saat DB dibuka tanda
tangan divalidasi; tidak cocok berarti DB basi — isinya dibuang dan dibangun
ulang dengan warning, tidak pernah dipakai diam-diam (D19). Cache JSON lama
hanya tersisa sebagai sumber migrasi sekali jalan di `rag.rs`.

## Keluaran `ask`
Selalu berisi jawaban, diikuti daftar sumber `doc_id, hal. N`.

Sitasi bersifat deterministik (D14): `doc_id` dan `page` diambil dari
metadata chunk konteks terpilih dan dicetak kode (`main.rs`), bukan ditulis
LLM. Sejak D52, bila jawaban mengutip figur ≥6 digit, hanya chunk yang
memuat figur itu yang dikutip (fallback semua chunk bila tidak ada figur/
match — tidak pernah nol), dan preamble melarang spekulasi alasan perbedaan
angka. Bila model sendiri menjawab abstain, daftar `Sumber:` tidak dicetak.

Manifest korpus (D31): `index_cache/chunks.json` menyimpan per dokumen
`doc_id`, hash isi file, `chunker_version`, status (`Ok`/`Failed`), dan chunk
hasil parsing. Sync memakai ulang chunk yang hash + versinya cocok; beda
versi memaksa re-chunk. Satu korpus aktif: ganti `--dir` mengganti state.
Manifest XBRL (D37, `index_cache/xbrl.json`) memakai pola hash yang sama;
router numerik hanya menjawab dari konteks tanpa dimensi dan hanya bila
perusahaan+konsep+periode unik.

## Tokenisasi BM25 (D23, disesuaikan D42)
BM25 dihitung atas teks yang sama persis dengan teks embed dense (prefix +
teks). Aturannya sengaja polos:
- Huruf kecil dulu (Unicode lowercase).
- Token = rentang maksimal karakter alfanumerik Unicode; selebihnya pemisah.
  Kode dokumen terpecah per segmen tanda hubung (D42 juga menyatukan pemisah
  ribuan) — pertanyaan dinilai dari kemunculan bersama segmen-segmennya.
- Tanpa stopword dan tanpa stemming pada baseline.
- Boost field judul bagian (BM25F-style): token nama section dihitung tiga
  kali total agar query yang menyebut nama bagian menemukan chunknya.
- Fungsi tokenisasi murni di `retrieval.rs` (tanpa model), diuji unit.

## Prinsip
- Fungsi murni untuk logika (chunking, parsing, retrieval leksikal) agar
  mudah diuji tanpa model.
- Error dengan konteks: `.with_context(|| format!("reading {path}"))`.
- Async hanya di `rag.rs` dan `main.rs` (Rig memakai `tokio`). `ingest.rs`,
  `retrieval.rs`, dan `store.rs` sinkron.
