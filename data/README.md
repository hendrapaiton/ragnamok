# Korpus data

Korpus default sekarang adalah sampel dataset publik
**Azzindani/IDX_Financial_Statements** (CC BY 4.0, via
https://huggingface-proxy.pages.dev/datasets/Azzindani/IDX_Financial_Statements):
laporan keuangan triwulan I 2025 untuk BBCA, GOTO, dan TLKM, diambil per-file
dari `Financial_Statement_2025_Q2.zip` di dataset tersebut. ZIP terkecil
itu (3,5 GiB, file terpisah terkecil dari 8 ZIP dataset/total 128 GB)
pernah terunduh utuh dan diekstrak seluruhnya, lalu **dihapus kembali**
beserta ZIP-nya pada 2026-12-12 (bersih-bersih: semua yang bisa
diunduh ulang dibuang). Tersisa di folder ini hanya sampel aktif
8 PDF + 3 Instance di bawahnya; dataset ekstraksi bisa diambil ulang
per-ticker dari URL dataset bila dibutuhkan.

```
data/IDX_Financial_Statements/   (8 PDF, semua punya text layer)
```

Folder korpus SOP lama (`data/SOP/`, 15 PDF) dihapus permanen atas keputusan
user pada 2026-12-09 (D32) agar korpus default tidak ambigu. Folder ini
read-only bagi agen. Dataset penuh tersedia di URL di atas bila sewaktu-waktu
dibutuhkan (unduh per-ZIP per tahun, atau per-file via HTTP range).
