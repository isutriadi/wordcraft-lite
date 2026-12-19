# Penerbitan WordCraft Lite

Untuk versi v0.2.0 gunakan [halaman rilis](https://github.com/isutriadi/wordcraft-lite/releases/tag/v0.2.0). Semua unduhan disalin sebagai aset GitHub Release. Hapus artefak Actions hanya setelah memeriksa unduhan rilis. Menghapus rilis atau asetnya akan menghilangkan salinan tersebut.

## Cara kerja

1. Gunakan hasil Classic GUI yang sukses dari push ke `port/armv6-classic-gui` atau jalankan Classic GUI secara manual pada `main` setelah perubahan workflow ini digabung. Hanya run dari repositori ini yang dapat dipakai. Run pull request tidak memenuhi syarat penerbitan. Ambil SHA lengkap dan nomor run yang berhasil.
2. Siapkan cabang baru `release-lite/vX.Y.Z` dari commit yang sudah diuji. Salin workflow [publish-lite.yml](../../.github/workflows/publish-lite.yml) dan [release.json](release.json) ke cabang baru. Pastikan daftar dokumentasi dan catatan versi di workflow sesuai dengan versi yang akan diterbitkan.
3. Isi `source` dengan SHA commit yang diuji dan `run` dengan nomor run. Push perubahan berkas tersebut hanya saat penerbitan telah disetujui. Push ini memicu pembuatan tag **vX.Y.Z** dan prarilis publik. Tag menunjuk ke commit aplikasi yang sudah diuji, sedangkan workflow penerbitan tetap berada pada cabang rilis.
4. Workflow memeriksa identitas sumber dan status pengujian, menolak tag yang sudah ada, memverifikasi kedua ZIP dan menerbitkan enam aset. Paket ARMv6 memakai GNU hard-float. Paket desktop memuat build debug x86_64.
5. Buka halaman Releases dan periksa bahwa semua aset dapat diunduh. Jika seluruh berkas sudah diunduh dalam satu folder, jalankan `sha256sum -c SHA256SUMS.txt`. Bandingkan SHA tag dengan `source`. Jangan pindahkan tag lama ketika merevisi aplikasi.

Bila artefak sudah kedaluwarsa sebelum penerbitan, jalankan kembali build yang sesuai dan periksa hasilnya. Jangan gunakan artefak dari commit lain untuk tag tersebut.

## Penomoran versi

Tag Lite (`v0.1.0`, `v0.2.0`) dinomori terpisah dari versi crate. Paket `wordcraft-lite` mewarisi `version.workspace` dari WordCraft induk, saat ini `0.21.0`, sehingga `Cargo.toml` tidak menunjukkan versi Lite. Gunakan nama tag dan SHA di `release.json` sebagai identitas rilis. Jika versi crate kelak diselaraskan dengan tag, lakukan sebelum build yang akan diterbitkan dan perbarui Cargo.lock dalam commit yang sama.

## Jalur CLI tanpa GUI (v0.1.0)

Prarilis [v0.1.0](https://github.com/isutriadi/wordcraft-lite/releases/tag/v0.1.0) memakai workflow lain, [armv6.yml](../../.github/workflows/armv6.yml). Workflow itu membangun `wordcraft-cli` dan contoh `lite_docx` untuk `arm-unknown-linux-musleabihf`, memeriksa instruksi dan atribut ELF ARMv6, lalu menjalankannya di QEMU ARM1176. Jalankan dari tab Actions. Kosongkan `version` untuk build dan pemeriksaan saja. Isi `version` dengan tag baru untuk membuat tag dan prarilis berisi biner yang lolos pemeriksaan. Jalur ini tidak membangun editor GUI.

## Letak berkas

`publish-lite.yml` dan `release.json` juga tersedia di `main` sebagai acuan. Workflow hanya berjalan pada push ke cabang `release-lite/v*`, jadi perubahan di `main` tidak menerbitkan apa pun. `release.json` di `main` masih menunjuk ke v0.2.0. Ganti isinya hanya di cabang rilis yang baru.
