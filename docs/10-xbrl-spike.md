# 10. Spike XBRL (dasar Fase 9): layak untuk angka eksak

Status: spike sekali pakai (Python) yang kesimpulannya diimplementasikan
sebagai produk di Fase 9 (D37). Keputusan spike: D36.

## Metode
Dataset Azzindani/IDX_Financial_Statements mengemas per tahun satu ZIP
raksasa (`Financial_Statement_2025_Q2.zip`, 3,7 GB) berisi arsip per
ticker/periode: `…_XBRL.zip` (render HTML) dan `…_Instance.zip` (berisi
`instance.xbrl` + `Taxonomy.xsd`). Spike mengunduh entri ZIP per ticker
lewat HTTP range request (baca central directory di ekor ZIP, ambil byte
entri terpilih) untuk BBCA, TLKM, GOTO — total ±450 KB, bukan 3,7 GB.

## Temuan
Struktur instance seragam dan mudah diparsing (XML satu baris dari
generator Fujitsu, konteks bernama bermakna):

| Kebutuhan golden | Konsep XBRL | Nilai terverifikasi |
|---|---|---|
| Total aset (semua emiten) | `idx-cor:Assets`, konteks `CurrentYearInstant` 2025-03-31 | BBCA 1.533.763.445.000.000; TLKM 299.546.000.000.000; GOTO 43.740.723.000.000 — cocok PDF |
| Aset lancar | `idx-cor:CurrentAssets` | GOTO 26.961.088.000.000 |
| Laba bersih | `idx-cor:ProfitLoss`, konteks `CurrentYearDuration` | BBCA 14.146.990.000.000 |
| Pendapatan bunga (bank) | `idx-cor:InterestIncome` | BBCA 24.366.718.000.000 |

- Konteks periode eksplisit per fakta (`CurrentYearInstant`,
  `PriorEndYearInstant`, `CurrentYearDuration`, `PriorYearDuration`) —
  tidak ada ambigusi kolom periode seperti di PDF.
- Atribut `decimals="-6"` dan `unitRef="IDR"` konsisten; nilai rupiah penuh,
  penyajian juta/miliar tinggal membagi menurut decimals.
- Nama entitas + kode emiten tersedia sebagai fakta DEI (`EntityName`,
  `EntityCode`) — pemetaan perusahaan tidak perlu tebakan nama file.
- Ukuran kecil: instance ±2,1 MB (BBCA), zip terkompresi ±130 KB per emiten.

## Kesimpulan spike → implementasi Fase 9 (D37)
**Layak, dan sudah diimplementasikan:** crate `zip` + `quick-xml`, sync
`xbrl.json`, router deterministik perusahaan×konsep×periode (termasuk
perbaikan konsep “jumlah aset” = `"Assets"`, D45), jawaban dicetak kode
dengan sitasi instance+konsep+periode. Pertanyaan non-numerik tetap lewat
jalur RAG PDF. Hasil live: 7/7 soal numerik golden eksak.
