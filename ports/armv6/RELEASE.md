# Penerbitan WordCraft Lite

Untuk versi v0.2.0 gunakan [halaman rilis](https://github.com/isutriadi/wordcraft-lite/releases/tag/v0.2.0). Semua unduhan disalin sebagai aset GitHub Release. Hapus artefak Actions hanya setelah memeriksa unduhan rilis. Menghapus rilis atau asetnya akan menghilangkan salinan tersebut.

## Cara kerja

1. Workflow Classic GUI membangun aplikasi dan menguji cabang `port/armv6-classic-gui`. Ambil SHA lengkap dan nomor run yang berhasil.
2. Siapkan cabang baru `release-lite/vX.Y.Z` dari commit yang sudah diuji. Salin workflow [publish-lite.yml](../../.github/workflows/publish-lite.yml) dan [release.json](release.json) ke cabang baru. Pastikan daftar dokumentasi dan catatan versi di workflow sesuai dengan versi yang akan diterbitkan.
3. Isi `source` dengan SHA commit yang diuji dan `run` dengan nomor run. Push perubahan berkas tersebut hanya saat penerbitan telah disetujui. Push ini memicu pembuatan tag **vX.Y.Z** dan prarilis publik. Tag menunjuk ke commit aplikasi yang sudah diuji, sedangkan workflow penerbitan tetap berada pada cabang rilis.
4. Workflow memeriksa identitas sumber dan status pengujian, menolak tag yang sudah ada, memverifikasi kedua ZIP dan menerbitkan enam aset. Paket ARMv6 memakai GNU hard-float. Paket desktop memuat build debug x86_64.
5. Buka halaman Releases dan periksa bahwa semua aset dapat diunduh. Jika seluruh berkas sudah diunduh dalam satu folder, jalankan `sha256sum -c SHA256SUMS.txt`. Bandingkan SHA tag dengan `source`. Jangan pindahkan tag lama ketika merevisi aplikasi.

Bila artefak sudah kedaluwarsa sebelum penerbitan, jalankan kembali build yang sesuai dan periksa hasilnya. Jangan gunakan artefak dari commit lain untuk tag tersebut.
