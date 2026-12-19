# WordCraft Lite • Tinjauan 19 Desember 2026

**Mulai dari pemformatan per seleksi dan per paragraf.** Saat ini satu format berlaku untuk seluruh draf. Surat dengan judul tebal di tengah dan isi biasa rata kiri menjadi contoh uji pertama. Pertahankan salinan sumber selama impor masih menghilangkan format.

| Acuan | Versi |
|---|---|
| Cabang | `port/armv6-classic-gui` |
| Prototipe awal | [6ba8bf1](https://github.com/isutriadi/wordcraft-lite/commit/6ba8bf14c4659cb3d783c096367c3d6900e19848) |
| Perubahan | [5887859](https://github.com/isutriadi/wordcraft-lite/commit/58878595910f517522f9e921773382bb1fc5f7f7) menambahkan kontrol klasik. [5660b64](https://github.com/isutriadi/wordcraft-lite/commit/5660b64e390811e350b28881f3c32d172c457c7a) memperbaiki pintasan format dan menambahkan matriks. |
| Bukti | [Selisih kode](https://github.com/isutriadi/wordcraft-lite/compare/6ba8bf14c4659cb3d783c096367c3d6900e19848...5660b64e390811e350b28881f3c32d172c457c7a) · [Pengujian 50430336160](https://github.com/isutriadi/wordcraft-lite/actions/runs/50430336160) · [Matriks saat diuji](https://github.com/isutriadi/wordcraft-lite/blob/5660b64e390811e350b28881f3c32d172c457c7a/docs/WORD-2002-CHECKLIST.md) |
| Sasaran | Raspberry Pi ARMv6 dengan RAM sistem 256 MB. Ulangi pada 512 MB. Belum terverifikasi pada perangkat fisik. |

## Perubahan yang dapat diperiksa

![Jendela WordCraft Lite dengan sembilan menu, dua toolbar, penggaris, draf dua baris dan bilah status](images/wordcraft-lite-2026-12-19.png)

Tangkapan layar asli dari pengujian desktop Linux x86_64. Teks uji diketik dan ditebalkan, lalu disimpan ke TXT. Tampilan tebal di layar tidak berarti berkas TXT menyimpan format.

| Bagian | Perubahan dan batas |
|---|---|
| Antarmuka | Menu bertambah dari tiga menjadi sembilan. Toolbar standar dan pemformatan terpisah. Penggaris hanya skala visual. Lembar putih belum menunjukkan batas halaman cetak. |
| Ikon | [Sembilan pola asli](https://github.com/isutriadi/wordcraft-lite/blob/5660b64e390811e350b28881f3c32d172c457c7a/apps/wordcraft-lite/src/icons.rs) berukuran 16 × 16 piksel, 4 bit per piksel. Data pola memakai 9 × 128 = 1.152 byte. Redo mencerminkan Undo. Angka ini tidak mencakup palet, geometri atau biaya rendering. |
| Pemformatan | [Editor klasik](https://github.com/isutriadi/wordcraft-lite/blob/5660b64e390811e350b28881f3c32d172c457c7a/apps/wordcraft-lite/src/classic.rs) menyediakan tiga keluarga DejaVu, ukuran, tebal, miring, garis bawah dan tiga perataan. Format berlaku ke seluruh draf. Zoom hanya memengaruhi tampilan. |
| Berkas | [Buka dan simpan](https://github.com/isutriadi/wordcraft-lite/blob/5660b64e390811e350b28881f3c32d172c457c7a/apps/wordcraft-lite/src/main.rs) mendukung TXT dan DOCX. Ekspor DOCX menulis format umum. Impor DOCX hanya mengambil teks badan. Menyimpan salinan tidak mengembalikan tabel, gambar atau gaya sumber. Tujuan yang sudah ada ditolak. |
| Penyuntingan | Tersedia perintah clipboard, pembatalan pengetikan, simbol, hitungan kata dan teks bertab. Menu Table belum menghasilkan sel tabel. |
| Cakupan | Dari 81 kelompok pembanding Word 2002, 5 tersedia, 17 terbatas dan 59 belum tersedia. Sebanyak 44 kelompok berprioritas P1. Kategori prioritas dapat mencakup ketiga status. |

## Bukti pengujian pada 5660b64

| Pengujian | Hasil | Batas kesimpulan |
|---|---|---|
| [Build ARMv6](https://github.com/isutriadi/wordcraft-lite/actions/runs/50430336160/job/155601962579) | Atribut ELF ARMv6, VFPv2, hard-float. Dua uji lulus di QEMU ARM1176. | Jalur ARM menguji mesin dokumen tanpa membuka jendela. |
| Perlindungan data | Uji menyimpan salinan DOCX, menolak penimpaan, membaca teks kembali dan menjaga draf yang sudah diubah. | Belum menguji kegagalan akibat media penuh. |
| Format DOCX | Mesin dokumen membaca kembali dua paragraf dengan ukuran 14, tebal, miring, garis bawah dan rata tengah. | Kedua paragraf memakai format yang sama. GUI masih mengimpor teks saja. |
| [Desktop Linux](https://github.com/isutriadi/wordcraft-lite/actions/runs/50430336160/job/155601962804) | Dua uji lulus. [Skrip GUI](https://github.com/isutriadi/wordcraft-lite/blob/5660b64e390811e350b28881f3c32d172c457c7a/ports/armv6/gui-smoke.sh) membuka jendela, mengetik dua baris, menekan Ctrl+B, menyimpan TXT dan membandingkan isinya per byte. | Xvfb dan Mesa dengan rendering software. Uji ini tidak mencakup semua menu. |
| Memori proses | VmRSS dan VmHWM masing-masing 127.428 KiB, sekitar 124,4 MiB, sesudah penyimpanan. | Satu sampel debug x86_64. Belum ada angka RAM atau latensi Pi. |

Untuk mengulang pengujian, gunakan [workflow versi acuan](https://github.com/isutriadi/wordcraft-lite/blob/5660b64e390811e350b28881f3c32d172c457c7a/.github/workflows/classic-gui.yml) beserta [skrip ARMv6](https://github.com/isutriadi/wordcraft-lite/blob/5660b64e390811e350b28881f3c32d172c457c7a/ports/armv6/gui-build.sh). Artefak sementara dijadwalkan kedaluwarsa 19 Maret 2027. Tangkapan layar di atas disimpan di repo agar tetap dapat ditinjau.

## Urutan pengembangan yang disarankan

Ini usulan urutan pekerjaan. Gunakan [matriks aktif](WORD-2002-CHECKLIST.md) untuk melacak status. Uji RAM sejak awal pada Pi yang tersedia dan ulangi sesudah setiap tahap. Tahap keenam dipakai untuk optimasi terarah berdasarkan hasil pengukuran.

| Urutan | Pekerjaan | Kriteria penerimaan |
|---|---|---|
| 1 | Format per seleksi dan paragraf • FORMAT-01, FORMAT-02, FORMAT-05, EDIT-05 | Buat judul tebal rata tengah dan isi biasa rata kiri. Ubah satu kata, batalkan dan ulangi. Teks di luar seleksi tetap utuh. |
| 2 | Pertahankan format saat impor dan ekspor DOCX | Buka surat tahap 1 di GUI, ubah satu kata, simpan salinan dan buka lagi. Bandingkan teks, gaya tiap rentang dan perataan. Beri tahu pengguna jika ada bagian yang tidak dapat dipertahankan. |
| 3 | Dialog Open dan Save As • FILE-04, FILE-07 | Telusuri folder dengan keyboard, buka nama berkas berspasi dan batalkan dialog tanpa mengubah draf. Uji tujuan yang sudah ada dan folder tanpa izin tulis. |
| 4 | Ukuran A4 dan F4, orientasi, margin serta batas halaman • FILE-10 sampai FILE-12, VIEW-07 | Catat ukuran F4 yang dipakai dalam milimeter. Uji surat dua halaman dalam kedua orientasi. Cocokkan margin dan pemisah halaman dengan keluaran cetak atau PDF. |
| 5 | Tabel dengan sel asli • TABLE-01 sampai TABLE-07 | Buat tabel 3 × 4, gabung dan pecah sel, ubah lebar serta garis, lalu simpan dan buka kembali. Uji pengulangan kepala tabel pada laporan tiga halaman. |
| 6 | Optimasi RAM dan respons pada perangkat | Bandingkan versi sebelum dan sesudah dengan dokumen, desktop dan driver yang sama. Tinjau beban font, rendering dan dokumen. Verifikasi alur buka, ketik, simpan dan buka ulang tanpa kehilangan data, kehabisan memori atau swap terus-menerus. |

## Catatan untuk peninjau berikutnya

Gunakan data sintetis. Mulai dengan draf kosong dan surat satu halaman, lalu laporan 10 dan 100 halaman jika batas editor memungkinkan. Catat jika berkas ditolak. Jangan menandainya sebagai pengujian yang berhasil.

1. Catat tanggal, commit, ID matriks, model Pi, RAM fisik, OS, driver, resolusi dan konfigurasi swap. Ikuti [protokol pengukuran](PORTING-ARMv6.md#cara-melanjutkan).
2. Ulangi skenario minimal tiga kali. Catat waktu mulai, buka dan simpan, respons mengetik, VmRSS, VmHWM, MemAvailable dan aktivitas swap.
3. Rekam hasil yang diharapkan, hasil aktual, bukti dan keputusan berikutnya. Perbarui matriks aktif bila perilaku terverifikasi. Simpan tinjauan baru dengan nama bertanggal agar catatan ini tetap menjadi pembanding.
