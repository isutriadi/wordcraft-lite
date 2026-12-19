# WordCraft Lite • Format per seleksi dan per paragraf

19 Desember 2026 • [Acuan v0.2.0](REVIEW-ARMv6-2026-12-19.md) • [Panduan editor](../ports/armv6/GUI.md) • [Matriks fitur](WORD-2002-CHECKLIST.md)

## Perubahan yang diuji

Tahap pertama telah diterapkan. Pilih judul, tekan Ctrl+B dan Ctrl+E, lalu pilih satu kata di paragraf berikutnya dan tekan Ctrl+I. Penebalan berlaku pada pilihan, perataan pada paragraf. Tanpa seleksi, pengaturan huruf berlaku untuk teks berikutnya. Ctrl+R meratakan paragraf ke kanan. Ctrl+L tetap membuka kolom jalur berkas.

![Draf hasil buka ulang DOCX dengan judul tebal di tengah dan satu kata miring di paragraf kiri](images/lite-selection-2026-12-19.png)

Tahap kedua mencakup DOCX teks sederhana. [Modul pengeditan](../apps/wordcraft-lite/src/rich.rs) melacak posisi karakter Unicode, lalu menghitung panjang rentang dalam byte UTF-8 saat menulis DOCX. Riwayat undo dan redo mencatat teks, gaya, posisi seleksi dan perataan. Batas per arah adalah 32 keadaan atau anggaran data 2 MiB. Angka ini hanya mencakup isi riwayat.

**Batas kompatibilitas.** Gaya langsung disimpan untuk tiga keluarga DejaVu, ukuran bulat 8–48 pt, tebal, miring, garis bawah sederhana serta perataan kiri, tengah dan kanan. Jika badan dokumen tidak dapat dipetakan ke paragraf teks, aplikasi beralih ke teks biasa. Format bertema, tata letak, gambar, tabel dan bagian di luar teks badan belum dipertahankan. Salinan selalu memakai nama baru. Jangan membuang dokumen asli.

## Bukti

[Run 50455457564](https://github.com/isutriadi/wordcraft-lite/actions/runs/50455457564) menguji [8c255a9](https://github.com/isutriadi/wordcraft-lite/commit/8c255a92328e0ce5c7fe4a5b7d6d1011e4d90ed2).

- Lima uji lulus pada Linux x86_64 dan lima uji yang sama lulus pada QEMU ARM1176. Kasusnya mencakup penolakan penimpaan, format dua paragraf, seleksi terbalik, batas paragraf kosong, teks Unicode dan perubahan rentang setelah penyisipan atau penghapusan.
- Uji GUI X11 memeriksa XML DOCX, membuka kembali berkas, menyimpan TXT dan membandingkan teks per byte. Gambar di atas berasal dari jendela yang diuji.
- Sampel debug desktop dengan Mesa software GL mencatat VmRSS dan VmHWM 133.504 KiB (130,4 MiB). Skenario ini menambah penyimpanan dan pembukaan DOCX sehingga tidak dapat dibandingkan langsung dengan pengujian TXT sebelumnya. GUI dan RAM sistem Raspberry Pi 256 MB belum diuji.

## Berikutnya

1. Periksa sampel DOCX eksternal pada salinan. Catat perbedaan gaya turunan, font pengganti dan objek yang membuat impor turun ke teks biasa.
2. Prioritaskan dialog Open dan Save As yang dapat dinavigasi dengan keyboard, termasuk pembatalan dan perlindungan berkas lama. Lanjutkan dengan A4/F4 dan tabel asli menurut [urutan tinjauan awal](REVIEW-ARMv6-2026-12-19.md#urutan-pengembangan-yang-disarankan).
3. Ulangi [pengukuran Pi](PORTING-ARMv6.md#cara-melanjutkan) pada 256 MB dan 512 MB, khususnya ketika mengedit draf panjang dan menjalankan undo berkali-kali.
