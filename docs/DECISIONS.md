# Keputusan

Format: ID, keputusan, alasan singkat, alternatif yang ditolak.
Dokumen ini ditulis ulang ringkas dari nol (D55); nomor keputusan lama
dipertahankan agar rujukan silang di dokumen lain tetap sah.

## Fondasi
- **D1 Framework Rig** — dipakai untuk embedding, vector store awal, dan
  chat. Alternatif: HTTP manual ke provider (ditolak: tujuan belajar Rig).
- **D2 Vector store awal** — in-memory untuk fase awal (kemudian D41).
- **D3 Provider fase 3–4** — NVIDIA API lewat provider OpenAI-compatible
  Rig, key dari environment (direvisi 2026-12-09 atas keputusan user).
  Alternatif lokal Ollama tetap didokumentasikan. Alasan: host tanpa GPU,
  latensi API ±40 ms (docs/07-host-resources.md).
- **D6 Bahasa** — kode, komentar, identifikasi, dan pesan commit Inggris;
  penjelasan ke pengguna Bahasa Indonesia.
- **D7 Versi Rig terpin `=0.47.2`** — diverifikasi dari source registry,
  bukan ingatan (docs/03). Alternatif: versi melayang (ditolak: API berubah cepat).
- **D8 Crate PDF `pdf-extract = "=0.12.1"`** — hasil benchmark melawan
  oracle `pdftotext -layout` pada 3 file uji (kolom, urutan tabel).
- **D11 Skill lokal** — hanya `security-audit` di `.opencode/skills/`;
  skill UI/web/copywriting dihapus atas permintaan user (tidak relevan
  untuk CLI Rust). Alternatif: pertahankan semua (ditolak: keep it small).
- **D12 Binary lokal `.opencode/` dihapus** — salinan binary dan
  `node_modules` bukan binary aktif PATH, ±515 MB.
- **D15 Fase 0 minimal & reproducible** — `default-features = false` +
  fitur seperlunya, `serde_json/float_roundtrip`, lint
  `unwrap_used`/`expect_used = "deny"` (+ izinkan di test), lockfile dipakai
  verify. Alternatif fitur default Rig (ditolak: menyeret binary coding-agent).
- **D18 Skrip & `.gitignore`** — check corpus memeriksa poppler dulu,
  mencari `*.pdf` case-insensitive rekursif di bawah `data/`;
  `index_cache/`, `models/`, `.env` tidak pernah ter-commit.
- **D22 Prasyarat Fase 0 & urutan verify** — gerbang permissions pertama,
  lalu fmt/clippy/test/build/corpus, semuanya berhenti di kegagalan pertama.
- **D24 Anggaran RPM 40/menit** — operasional 30 RPM (limiter 2 detik),
  batch embedding 32 teks/request, retry 429 lewat limiter (docs/06-nvidia-models-rpm.md).
- **D30 Skill ponytail + grilling ditambahkan** — sesuai pilihan pengguna
  untuk disiplin kesederhanaan dan interogasi rencana.
- **D43 Permission/ownership policy** — pohon proyek milik user berjalan:
  folder 755, berkas 644, hanya `scripts/*.sh` executable, tidak ada
  world-writable, `.env` wajib 600/400; ditegakkan langkah pertama verify.
- **D60 Dependensi Fase 1 (eksekusi ulang)** — `pdf-extract =0.12.1` (D8;
  ditegaskan ulang pada benchmark 3 file vs oracle `pdftotext -layout`:
  recall kata pdf-extract 0,999–1,000 vs lopdf 0,936–0,941 dan 0 kata pada
  GOTO), `anyhow` (stack kanonis, konteks error), `euclid =0.20.5` hanya
  tipe (`Transform2D`) untuk `OutputDev` pdf-extract. Alternatif ditolak:
  `lopdf` sebagai dependensi proyek (hasil benchmark di atas; hanya dipakai
  scratch di luar repo) dan hitung matriks transform manual (rawan urutan
  `post_transform`).
- **D61 TLS + transport `input_type` (Fase 3 live)** — fitur facade Rig
  menjadi `["reqwest", "rustls"]`: tanpa TLS stack, `rig-reqwest` aktif
  tanpa fitur apa pun dan semua request HTTPS gagal (`error sending
  request`) — terbukti dengan jaringan sehat (curl 200) vs `cargo tree`
  features kosong. NVIDIA menolak embedding tanpa `input_type` untuk model
  asymmetric (400, D9): diselesaikan dengan middleware `HttpMiddleware`
  terverifikasi `rig-scout` pada source terpin — `before_request_body`
  menyuntikkan `input_type` hanya untuk path `/embeddings`, dengan dua
  instance terparameterisasi (`passage` untuk dokumen via builder, `query`
  untuk `embed_text`) karena kedua bentuk request identik di lapisan
  transport. Alternatif satu wrapper `HttpClientExt` penuh ditolak:
  middleware adalah jalur terpendek yang terverifikasi (hook body resmi +
  `with_middleware`).
- **D62 Strategi jawaban Fase 4** — fitur facade Rig ditambah `agent`
  (wajib untuk `AgentBuilder`, `rig-agent` tipis tanpa HTTP client sendiri).
  Konteks jawaban = 4 chunk BM25 teratas; gerbang abstain = skor dense
  terbaik dengan ambang Fase 3 **0,3759** (kalibrasi ulang 0,37 adalah D48
  pada pipeline akhir, bukan Fase 4). Model chat `.chat()` bukan
  `.completion()` (D10), agent dibangun `AgentBuilder::new(model)
  .preamble(…).build()` (sinkron, tanpa `client.agent()` yang tidak ada di
  0.47.2), jawaban via `agent.prompt(…).await.output()` dengan retry maks.
  3× backoff linear (D52). Sitasi/lista `Sumber:` dicetak kode dari metadata
  (D14) dan dipersempit ke chunk pemuat figur yang dikutip (D52).
- **D63 Audit ulang Fase 5 (eksekusi ulang)** — eksperimen baru pada
  korpus IDX kini (bukan angka era pra-D32 di `docs/08` seksi 1):
  `rig-fastembed` lokal MultilingualE5Small (384d) mengukur
  recall@3 **0,000** / MRR **0,007** vs NVIDIA remote 0,125/0,054 dan
  BM25 0,250/0,126 pada chunk yang sama; embed penuh 264 dtk vs 12m22s
  remote (limiter D24) tetapi kualitas dan margin skor (0,89–0,93
  terkompresi) tidak layak produksi. Lokal bukan dependensi proyek sama
  sekali (lebih kecil dari feature-gated D29) sampai kebutuhan offline
  benar-benar muncul. `rig-candle` 0.47.2 diverifikasi ulang sebagai
  completion, bukan embedding. Fine-tuning tetap tidak terpicu (D25:
  kegagalan numerik/eksak, bukan mismatch bahasa). Deploy tetap ditunda
  (D26 belum terpenuhi). Detail: addendum `docs/08` seksi 5.
- **D64 Hasil Fase 7 (berhenti di gerbang)** — judul sampul kini nama
  perusahaan (`PT … Tbk`, `extract_title` v2, `CHUNKER_VERSION=2`,
  `PREFIX_VERSION=2`) terukur pada korpus IDX: BM25 recall@3 tetap 0,250
  tetapi MRR 0,126→**0,233**; dense recall@3 0,125→**0,250** dan MRR
  0,054→**0,214**. Gerbang 0,50 **tidak tercapai** oleh metode mana pun —
  fase dinyatakan berhenti di gerbangnya (bukan ditutup diam-diam).
  Perubahan judul **dipertahankan** karena kedua metode membaik.
  Konteks jawaban tetap BM25 (MRR tertinggi; alasan D34 beralih ke dense
  tidak berlaku pada pengukuran ini). Threshold abstain dikalibrasi ulang
  untuk distribusi prefix-v2: midpoint (0,5878; 0,2457) = **0,4167**,
  menggantikan 0,3759 Fase 3. Chunk 1200→500 tidak diulang: chunker
  proyek ini sudah 500 sejak Fase 2 (titik akhir historis D33).
- **D65 Hasil Fase 8 (berhenti di gerbang, campuran dipertahankan)** —
  seleksi ekstraksi per halaman: halaman bertipe tabel (rasio token
  numerik ≥ ambang pada teks plain) memakai ekstraksi plain, lainnya
  kolom koordinat (`read_pdf_mixed`, `CHUNKER_VERSION=3`). Sweep BM25
  pada pipeline kini: ambang 0,15 → recall@3 0,375/MRR 0,268; **0,12 →
  0,375/0,292**; 0,08 → 0,375/0,286 (kolom-murni Fase 7: 0,250/0,233).
  Diadopsi **0,12** (MRR terbaik; selisih dari 0,08 dalam derau satu
  peringkat). Dense pada 0,12: recall@3 tetap 0,250, MRR 0,214→**0,297**.
  Gerbang 0,50 tetap tidak tercapai — fase berhenti di gerbangnya dan
  pekerjaan numerik diteruskan ke spike/jalur XBRL (Fase 9, D36/D37).
  Campuran **dipertahankan** (dominan pada kedua metode). Konteks tetap
  BM25. Threshold abstain dikalibrasi ulang: (0,5384; 0,2457) → **0,3921**.
  `ensure_vectors` kini memangkas vektor id basi dari cache (manifest
  adalah sumber kebenaran; sejak Fase 8 cache adalah 11.893 tepat).
- **D66 Pasca-Fase 9 irisan 1 (D38+D41)** — OCR selektif (D38) terpasang:
  dokumen <10 halaman & <10 kata hasil ekstraksi jatuh ke OCR
  `pdftoppm`+`tesseract` (`ind+eng` bila tersedia); selain itu tetap
  `Failed` terisolasi, tanpa OCR massal. Vector store pindah ke
  SQLite+sqlite-vec (`src/store.rs`, D41): skema vec0
  `float[dim] distance_metric=cosine`, meta bertanda tangan
  model|prefix|dim divalidasi saat dibuka, migrasi sekali jalan dari
  cache JSON lama (rename `.json.migrated`, lalu dibuang) — 11.893
  vektor termigrasi tanpa re-embed, DB 97 MB vs JSON 272 MB, angka
  dense/eval identik (f32 storage). Batas KNN vec0 4096/query di-clamp
  di `VectorStore::search`. Cache JSON pensiun sebagai sumber kebenaran
  (tersisa hanya jalur impor migrasi). Dependensi: `rusqlite =0.32`
  bundled + `sqlite-vec =0.1.9` sesuai D41.
- **D67 Pasca-Fase 9 irisan 2 (D42/D46/D47/D48)** — konteks jawaban kini
  dua tahap (D42): 4 leksikal + 2 dense terisi sampai 6, dedup;
  ranking dense dan gerbang abstain dibaca **pasca-filter emiten**
  (deteksi dari token inti judul `PT …`, alias telekomunikasi→telkom;
  D47). Dua varian reranker leksikal di atas BM25 top-100 diukur dan
  **ditolak** (coverage v1 dan issuer/phrase v2 sama-sama menurunkan
  golden recall@3 0,375→0,125; boost terbatas tak mengangkat baris
  tabel rank ~400) — tahap leksikal mempertahankan urutan BM25.
  Holdout 17 parafrase ditulis sebagai gerbang regresi CI: terukur
  recall@3 **0,294 → gerbang ≥0,8 FAIL pada pipeline ini** (referensi
  0,824 dicapai dengan chunker v9 mereka; holdout tidak dipakai tuning).
  Isolasi `--dir` lengkap (D46) sudah dipenuhi mekanisme Fase 6/9
  (validasi himpunan+hash kedua jalur, gagal-tertutup); irisan ini
  menutup celah filter-emiten pada gerbang. Kalibrasi ulang D48 pada
  pipeline terfilter: positif terlemah 0,5384 vs Q7 0,2457 → threshold
  tetap **0,3921**. Judul sampul dipotong ke span `PT … Tbk`
  (`CHUNKER_VERSION=4`, `PREFIX_VERSION=3`). Dua bug live diperbaiki:
  store basi-prefix kini di-reset segera (bukan terpakai diam-diam,
  dengan tes regresi), dan embedding per-batch retry 3× backoff
  (502 provider saat re-embed 12 menit).
- **D68 Pasca-Fase 9 irisan 3 (D50/D51) + sweep D52** — timing lokal
  `Instant` per seksi di `--eval` (D50, tanpa dependensi baru; terpisah
  dari metrik kualitas). Benchmark criterion `=0.8.2` di
  `benches/perf.rs` (pengecualian D51; modul sumber di-include via
  `#[path]`, tanpa target lib baru), terukur pada host ini (optimized,
  11.893 chunk): build index BM25 **116 ms**, search semua dokumen
  **5,47 ms/query**, reranked **6,05 ms/query** — orde yang sama dengan
  angka referensi D51 (123 ms / 3,24 / 1,86) pada korpus/chunker
  berbeda. Sweep akhir D38–D52: semua keputusan terimplementasi di
  checkout ini kecuali dua batasan terdokumentasi — reranker D42
  ditolak oleh pengukuran (D67) dan gerbang holdout ≥0,8 FAIL
  (0,294; butuh redesign chunker kelas v9, di luar lingkup pasca-Fase 9
  tanpa keputusan roadmap baru). Item D52 lain (sitasi per figur,
  preamble anti-spekulasi, retry chat maks. 3×, set non-blind diterima
  sebagai batasan F5) sudah terpasang sejak fase masing-masing.

## Data & korpus
- **D4 Prefix metadata** — teks embed selalu `[doc_id | title | section] text`;
  potongan tabel tanpa konteks tidak mengenali dokumennya.
- **D5 Metadata dari isi dokumen**, bukan nama file (keduanya bisa berbeda).
- **D13 Chunk header per dokumen** — *pensiun*: digantikan chunker generik D31.
- **D19 Identitas chunk & cache** — `chunk_id` FNV-1a atas
  `(doc_id, page, section, index, text)`; kunci cache
  hash(teks+model+prefix_version) + validasi model/dimensi; basi dibangun ulang.
- **D20 Benchmark ekstraksi Fase 1** — bukti D8 (oracle poppler).
- **D27 Ekstraksi per kolom untuk halaman bagian** — kemudian digenerikkan D31.
- **D31 Korpus generik penuh + sync manifest** — satu chunker generik untuk
  semua PDF ber-text-layer; `ingest` sync dari `index_cache/chunks.json`
  (hash file + `CHUNKER_VERSION`): baru/ubah diproses, hapus dibuang,
  korup/tanpa teks → `Failed`; satu korpus aktif. Pendekatan jalur ganda
  lama+generik ditolak (mengalahkan pengukuran generik penuh).
- **D32 Dataset diganti ke IDX Financial Statements** — atas perintah user;
  korpus sebelumnya dihapus permanen dari disk. Golden set + check_corpus
  disesuaikan. Trial awal retrieval numerik buruk (BM25 0,000/dense 0,125)
  → pekerjaan lanjut Fase 7–9, bukan mekanik sync.
- **D35 Halaman tabel** — ekstraksi per halaman (tabel→plain) via sweep
  rasio numerik {0,15; 0,12; 0,08}; 0,08 diadopsi; gerbang kualitas tidak
  tercapai (BM25 0,250, dense turun 0,250) → spike XBRL.
- **D38 Fallback OCR selektif** — hanya dokumen <10 halaman dengan <10 kata
  hasil ekstraksi; selain itu `Failed` + warning. OCR massal ditolak.
- **D39 Rename aplikasi ke `idx-rag`** — package Cargo + nama perintah clap
  diganti; judul README/AGENTS/draft issue diselaraskan.
- **D40 Sync hanya di `ingest`** — `ask`/`--retrieve-only`/`--eval` read-only,
  menolak `--dir` tak cocok; one-bad-PDF tidak menggagalkan korpus.
- **D41 Vector database SQLite + sqlite-vec** — `index_cache/vectors.db`,
  `rusqlite 0.32` (bundled) + `sqlite-vec =0.1.9`, exact search. Alternatif:
  server eksternal (perlu proses), store lebih berat, JSON in-memory (pensiun).

## Retrieval & jawaban
- **D9 Model embedding** — `nvidia/nemotron-3.5-embed-1b`, 2048d terverifikasi
  live; kandidat lain tidak callable di akun (410/404). Asymmetric → wrapper
  `input_type` lokal (draft issue upstream disiapkan terpisah; berkasnya
  tidak disimpan di repo ini).
- **D10 Model chat** — `.chat()` bukan `.completion()`; model awal
  `bolt-e4b` kemudian DEGRADED (lihat D49).
- **D14 Sitasi deterministik + abstain skor** — sitasi dari metadata chunk
  terpakai dicetak kode, bukan LLM; di bawah ambang skor `ask` abstain
  tanpa memanggil model. Alasan: LLM bisa mengarang nomor/halaman, dan
  kepatuhan prompt bukan gerbang.
- **D16 Baseline BM25 sebelum hybrid** — korpus kecil: BM25 polos tanpa
  dependensi baru cukup; hybrid hanya bila data mendukung.
- **D17 Gerbang golden set** — perluasan golden set wajib selesai sebelum
  metrik diukur; recall@3 dan MRR selalu dilaporkan bersama.
- **D21 Perluasan golden set milik Fase 1** — bahan bakunya teks ekstraksi
  fase itu sendiri, terverifikasi per fakta.
- **D23 Tokenisasi BM25** — lowercase Unicode, token = rentang alfanumerik
  maksimal, tanpa stopword/stemming pada baseline; kode dokumen terpecah
  per segmen tanda hubung.
- **D28 Strategi Fase 4 awal** — konteks dari BM25, gerbang dari cosine
  dense; RRF bobot sama ditolak terukur (melukai BM25, gate tak terpisah).
  *Direvisi D34/D42 untuk korpus IDX.*
- **D33 Fase 7 tuning IDX** — judul perusahaan (`PT…Tbk`), chunk 500 char,
  konteks dense: gerbang 0,50 tidak tercapai (dense 0,375) dan fase
  dinyatakan berhenti di gerbangnya.
- **D34 Konteks dari ranking dense** — revisi D28 untuk korpus IDX
  (dense 0,375 > BM25 0,125 saat itu). *Digantikan D42 untuk pemilihan konteks.*
- **D42 Retrieval dua tahap** — reranker leksikal atas 100 kandidat +
  konteks 4 leksikal + 2 dense = 6; RRF dihapus; chunker v9, tokenizer
  pemisah ribuan, prefix v3 berisi section, filter emiten. Golden
  BM25 mentah 0,375 → reranked 0,750; holdout 17 soal, gerbang CI ≥ 0,8.
  Keterbatasan: set non-blind, mayoritas numerik; dense pasca-D42 lemah.
- **D45 Router XBRL “jumlah aset”** — konsep dibandingkan terhadap konsep
  instance; frasa alami itu kini ter-route ke `"Assets"` (label tampilan
  tetap “Total aset”), ada test route.
- **D46 Isolasi `--dir` lengkap** — jalur RAG validasi `all`, jalur XBRL
  validasi arsip sumber di bawah `--dir`; folder kosong/parsial ditolak.
- **D47 Penerimaan audit lanjutan** — gerbang abstain pasca-filter emiten,
  isolasi XBRL berbasis hash isi, alias `telekomunikasi -> telkom`.
- **D48 Ambang abstain 0,37** — kalibrasi live: positif terlemah 0,5283 vs
  negatif 0,2064, midpoint 0,3674 diadopsi 0,37.
- **D49 Chat model `z-ai/glm-5.3-flash`** — terukur live menggantikan model
  DEGRADED; kandidat 404/504 pada akun yang sama ditolak dengan bukti.
- **D50 Benchmark P0** — timing lokal `Instant` di jalur eval (tanpa
  dependensi baru), terpisah dari eval kualitas.
- **D51 Benchmark P1** — `criterion = "=0.8.2"` sebagai dev-dependency +
  `benches/perf.rs`; hasil: build 123 ms, search_all 3,24 ms/q,
  reranked 1,86 ms/q (optimized). Alternatif harness manual (ditolak:
  tanpa statistik).
- **D52 Resolusi QA (2026-12-15)** — sitasi dipersempit ke chunk memuat figur
  yang dikutip (fallback tidak pernah nol), preamble anti-spekulasi angka,
  chat retry maks. 3× backoff linear lewat limiter, test live gerbang
  ditulis ulang mengikuti alur D42; artefak kolom Notes & set non-blind
  diterima terdokumentasi.

## Jalur numerik XBRL
- **D36 Spike XBRL layak** — instance terstruktur, konteks periode
  eksplisit, decimals/unit konsisten, DEI memberi nama entitas (docs/10-xbrl-spike.md);
  unduhan per-entri ±450 KB via HTTP range, bukan ZIP 3,7 GB penuh.
- **D37 Fase 9 jalur XBRL** — ingest `*_Instance.zip` (`zip` + `quick-xml`),
  cache `xbrl.json`, parser konteks tanpa dimensi, router
  perusahaan×konsep×periode, jawaban numerik dicetak kode tanpa LLM;
  di luar pola → jalur RAG. Terpenuhi 7/7 soal numerik golden live eksak.

## Fase 5 (stretch)
- **D25 Fine-tuning ditunda** — hanya eksperimen pasca-MVP bila baseline
  menunjukkan mismatch bahasa domain; golden set tidak boleh masuk data
  latih. Gerbang tidak terpicu (docs/08-fase5-audit.md).
- **D26 Deploy Vercel pasca-MVP** — hanya bila artifact index pra-embed,
  korpus privat di luar git, dan proteksi kuota 40 RPM di endpoint publik.
- **D29 Hasil audit Fase 5** — `candle` 0.47.2 = completion bukan embedding;
  `fastembed` lokal opsional feature-gated (default mati), margin gerbang
  terlalu tipis untuk jalur produksi (docs/08-fase5-audit.md).

## Tata kelola repo & dokumen
- **D44 Dokumen aktif = cermin kode** — dokumen bertanggal adalah arsip;
  kebenaran kini dibaca dari dokumen aktif + DECISIONS ini.
- **D53 Pembersihan referensi korpus lama** — seluruh dokumentasi ditulis
  ulang terminologinya atas keputusan pengguna; pencarian istilah lama = 0.
- **D54 Pembersihan rujukan workflow eksternal** — catatan fase 6 kini hanya
  D31 di dokumen ini; tidak ada isi keputusan yang berubah.
- **D55 Penulisan ulang seluruh `docs/` dari nol** — atas keputusan pengguna:
  semua dokumen ditulis ulang bersih berterminologi kini (angka historis
  dipertahankan dengan label sumbernya, arsip panjang diringkas per-temuan);
  nomor D1–D54 dipertahankan sebagai jangkar rujukan.
- **D56 Penataan ulang repo untuk mulai dari 0** — atas keputusan pengguna:
  roadmap eksekusi lama dilebur ke `docs/04-roadmap.md` (satu roadmap);
  `docs/` dinomori ulang tanpa celah (06 model NVIDIA, 07 host, 08 audit
  Fase 5, 09 catatan belajar, 10 spike XBRL); `AGENTS.md`, `PROGRESS.md`,
  dan `README.md` dibuat baru sebagai file pendukung agen AI dengan
  checklist mulai dari Fase 0. Semua rujukan nomor lama diperbarui.
- **D57 Agents & skills dibangun ulang** — atas keputusan pengguna:
  `.opencode/agents/` ditulis ulang ramping (`rig-scout`, `reviewer`,
  `tutor`) selaras AGENTS.md kini; `.opencode/commands/` diselaraskan
  (`next`, `phase-done`, `verify`, `explain`). Set skills lama (bundel
  besar multi-file) diganti lima skill satu-berkas berbahasa proyek:
  `satu-fase`, `verifikasi-rig`, `jaga-sederhana`, `tanya-kritis`,
  `keamanan-lokal`. D11/D30 di atas kini historis.
- **D58 Superpowers tetap plugin OpenCode** — atas keputusan pengguna:
  plugin dinyatakan di `opencode.json` akar proyek (format V2 `plugins`),
  bukan sebagai skills lokal di `.opencode/skills/` (D57 tetap berlaku
  untuk skills lokal proyek). Terverifikasi: `opencode plugin check`
  melaporkan `superpowers 522986d (current)` pada OpenCode v2.5.1.
- **D59 Plugin Superpowers terpin eksak** — atas keputusan pengguna:
  entri plugin di `opencode.json` kini berkunci
  `#522986dabe61efd8bee711a6ffe30df679cf6195` (commit persis terverifikasi
  D58), bukan melayang mengikuti HEAD upstream. Alasan: selaras filosofi
  pin eksak proyek (D7/D15) — perilaku agen tidak berubah diam-diam oleh
  perubahan upstream; pembaruan hanya terjadi lewat perubahan hash yang
  disengaja + pemeriksaan ulang `opencode plugin check`. Alternatif
  dibiarkan melayang (ditolak: tidak reproducible antar mesin).

## Batasan terbuka (F-series)

Kode F1/F3/F4/F5 dipakai di `docs/04`, `docs/05`, dan `docs/09` untuk
batasan terdokumentasi berikut (F2 tidak dipakai di dokumen mana pun):

- **F1 Dense mentah lemah untuk angka** — pertanyaan numerik di luar peta
  XBRL tidak terangkat oleh skor dense mentah; jalur utama adalah reranked
  leksikal + XBRL deterministik (D37/D42).
- **F3 Presisi sitasi baru per figur** — sitasi dipersempit ke chunk yang
  memuat figur yang dikutip (D52), belum ke presisi per klaim jawaban.
- **F4 Belum ada gate jawaban end-to-end** — metrik yang ada adalah proxy
  context-recall (recall@3/MRR/needle-in-chunk), bukan penilaian jawaban
  otomatis dari ujung ke ujung.
- **F5 Set ukur kecil dan non-blind** — 9 golden + 17 holdout ditulis
  penulis aturan (D42); satu miss golden setara 12,5 poin persen.

## Angka kanonis kini

Satu rumah untuk angka terkini. Angka di dalam entri D di atas adalah
catatan historis saat keputusan itu diambil; tabel ini yang kanonis untuk
"kini" — bila hasil ukur baru masuk, ubah angka di sini (beserta entri
keputusan bila kebijakannya berubah), dokumen lain cukup menaut ke sini
lewat rujukan D-nya. **Presedensi:** bila kutipan angka di prosa dokumen
lain berbeda dari tabel ini, kutipannya yang salah dan wajib diperbaiki
ke tabel — tabel tidak pernah diperbaiki mengikuti kutipan, kecuali ada
hasil ukur/entri keputusan baru sebagai sumbernya. Angka dalam narasi
historis berlabel era dan nomor D-nya (mis. pengukuran Fase 7 di
`docs/04-roadmap.md`) adalah catatan masa itu, bukan klaim kini, dan
tidak tunduk pada presedensi ini. Ringkasan satu baris pada frontmatter
deskripsi skill/command/agen termasuk permukaan terikat-presedensi yang
sama: berguna untuk penemuan, bukan sumber nilai. Pemeriksaan otomatis
atas aturan ini menjadi bagian kriteria Fase 0 di `docs/04-roadmap.md`
(`scripts/verify.sh` yang dibuat pada fase itu), berdampingan dengan
pemeriksaan manual reviewer yang berlaku kini.

| Hal | Nilai kini | Sumber |
|---|---|---|
| Rig | `=0.47.2`, `default-features = false` | D7/D15 |
| Model embedding | `nvidia/nemotron-3.5-embed-1b`, 2048d | D9 |
| Model chat | `z-ai/glm-5.3-flash` | D49 |
| Anggaran API | 40 RPM keras; operasional 30 RPM, batch embedding 32 teks | D24 |
| Korpus default | 8 PDF + 3 instance XBRL Q1 2025, ±9.853 chunk | D32/D37 |
| BM25 mentah (golden) | recall@3 0,375 | D42 |
| Reranked dua tahap (D42) | golden 0,750; holdout 0,824; gerbang CI holdout ≥ 0,8 | D42 |
| Dense mentah IDX | 0,125 — lemah untuk angka, bukan jalur utama | D42 |
| Jalur XBRL | 7/7 soal numerik golden eksak live | D37 |
| Ambang abstain | 0,37 (kalibrasi: positif terlemah 0,5283 vs negatif 0,2064) | D48 |
| Bench lokal | build index 123 ms; search_all 3,24 ms/q; reranked 1,86 ms/q | D51 |
