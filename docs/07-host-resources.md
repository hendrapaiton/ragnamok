# 07. Sumber daya host dan kesimpulannya

Terukur langsung di mesin instabox ini (`lscpu`, `free`, `df`, cgroup, uji
tulis disk, latensi jaringan). Fokus: kelayakan host untuk tiap fase,
khususnya keputusan provider (D3 revisi ke NVIDIA API).

> **Status: potret pengukuran sekali waktu — bukan keadaan mesin kini.**
> Angka di dokumen ini direkam untuk menopang keputusan provider D3
> (direvisi 2026-12-09); tanggal kalender pengukuran aslinya tidak
> tercatat di repo, dan potret aslinya dipertahankan apa adanya sebagai
> catatan asal keputusan itu. Pengukuran ulang bertanggal 2026-12-15 ada
> di seksi terakhir dokumen ini. Angka yang mudah berubah — persentase disk terpakai,
> ruang bebas ±5.7 GiB, jejak `target/` dan registry cargo, versi
> toolchain, serta latensi jaringan — wajib **diukur ulang** sebelum
> dipakai mengambil keputusan baru. Yang bertahan sebagai dasar keputusan
> adalah kesimpulan kualitatifnya: host tanpa GPU, sehingga inferensi
> dilakukan remote (D3).

## Yang terukur
| Sumber daya | Hasil ukur |
|---|---|
| OS / arsitektur | Debian 13 (trixie), x86_64 |
| CPU | AMD EPYC, **4 core** (1 thread/core), tanpa kuota cgroup terbaca |
| RAM | **7.8 GiB total, ±6.6 GiB available**, swap 4.0 GiB (nyaris tak terpakai) |
| Disk proyek (`/data`) | 20 GiB, terpakai 72% saat diukur, bebas ±5.7 GiB — sumber daya paling ketat |
| Tulis disk | ±1.5 GB/s (uji 64 MiB direct) — cepat |
| GPU | **Tidak ada** |
| Jaringan | ke endpoint NVIDIA ±40 ms total; ke crates.io ±18 ms |
| Toolchain | rustc/cargo 1.99.0, poppler 25.03.0, python3 ada; Ollama tidak terpasang |
| Jejak build | `target/` ±1.8 GiB; registry cargo ±1.3 GiB (keduanya di `/data`) |

## Kelayakan per fase
Angka operasional pada tabel ini adalah potret asli pengukuran pertama;
angka kininya (disk sisa 8.6 GiB, latensi NVIDIA ±67–73 ms) ada di
"Pengukuran ulang 2026-12-15" di akhir dokumen ini.

| Fase | Layak? | Alasan |
|---|---|---|
| Scaffold/build | Ya, terbukti | Rig+reqwest+rustls terkompilasi ±35 detik; `verify.sh` hijau |
| Ekstraksi PDF + chunking | Ya, nyaman | Kerja teks CPU detik-an, RAM sepele |
| BM25/retrieval lokal | Ya | Indeks ±10 ribu chunk jauh di bawah RAM |
| Embedding dense **via NVIDIA API** | Ya, pilihan tepat | Latensi 40 ms; batch 32 teks pada 30 RPM operasional selesai dalam hitungan request |
| Embedding/chat **lokal CPU** | Tidak praktis | Tanpa GPU: download model besar ke disk yang tersisa ±5.7 GiB + inferensi CPU lambat untuk pemakaian interaktif |
| Fine-tuning lokal | Tidak | Tidak ada GPU; training adalah pekerjaan hosted terpisah (D25) |
| Deploy dari host ini | Tidak relevan | Host adalah tempat mengembangkan/menguji, bukan melayani publik (D26) |

## Kesimpulan
1. Host ini mesin **mengembangkan dan menguji** yang sangat layak, bukan
   mesin melayani model — selama inferensinya remote.
2. Keputusan NVIDIA API (D3) terkonfirmasi: tanpa GPU, alternatif lokal
   kalah di disk dan kecepatan sekaligus.
3. Disk `/data` paling ketat: jangan unduh model lokal besar-besaran di
   host ini; bila ruang menipis, `cargo clean` mengembalikan ±1.8 GiB dan
   build ulang hanya ±35 detik — keduanya jejak terukur **saat potret
   ini diambil**; ukur ulang sebelum mengandalkan angkanya kini.

## Pengukuran ulang 2026-12-15

Diukur langsung pada instans sandbox ini saat sesi audit putaran kedua
(`lscpu`, `free`, `df`, `rustc`/`cargo --version`, `pdftotext -v`,
`du`, timing `curl` 3×). Instans ini dibuat pada 2026-12-15 dengan kelas
yang sama dengan potret asli (4 vCPU, memori 8192 MiB, disk `/data`
20 GiB), sehingga perbandingannya bermakna:

| Sumber daya | Hasil ukur 2026-12-15 | vs potret asli |
|---|---|---|
| OS / arsitektur | Debian 13 (trixie), x86_64 | sama |
| CPU | AMD EPYC, **4 core** (1 thread/core, `nproc` 4), kuota cgroup tidak terbaca | sama |
| RAM | **7.8 GiB total, ±5.5 GiB available**, swap 4.0 GiB (nyaris tak terpakai) | sama kelas; available bergantung beban sesi |
| Disk proyek (`/data`) | 20 GiB, terpakai **57%**, bebas **8.6 GiB** | jauh lebih kosong → **8.6 GiB** adalah angka disk sisa kini, bukan ±5.7 GiB |
| GPU | **Tidak ada** (`/dev/nvidia*` tidak ada; `lspci` tanpa VGA/3D) | sama |
| Jaringan | NVIDIA **±67–73 ms** (3× curl); crates.io **±17–22 ms** | crates.io konsisten (±18); NVIDIA lebih lambat dari ±40 ms pada potret asli |
| Toolchain | rustc/cargo **1.99.0**, poppler **25.03.0**, python3 3.13.5 ada; Ollama tidak terpasang | sama persis |
| Jejak build | `target/` belum ada (checkout ini belum pernah di-build); registry cargo **±1.1 GiB** | registry serupa (±1.3 GiB); `target/` kini nol |

**Kesimpulan perbandingan:** kelas perangkat dan seluruh kesimpulan
kelayakan kualitatif di atas tidak berubah — tetap tanpa GPU, tetap
inferensi remote (D3), tetap disk `/data` sumber daya paling ketat. Yang
bergerak hanyalah angka operasionalnya: ruang bebas kini 8.6 GiB dan
latensi NVIDIA terukur ±67–73 ms pada sesi ini. Bila kelak instans ini
diganti lagi, seksi ini yang tidak lagi berlaku dan wajib diukur ulang
dengan cara yang sama.
