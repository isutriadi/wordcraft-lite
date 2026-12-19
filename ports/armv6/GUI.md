# WordCraft Lite dengan tampilan klasik

Ini editor draf X11 untuk Linux. Aplikasi memakai Rust, eframe dengan renderer Glow, wordcraft-doc dan wordcraft-docx. Editor terpisah dari aplikasi desktop lengkap sehingga tidak perlu memuat ribbon, server otomasi, pemeriksa ejaan atau mesin tata letak cetak. Glow tetap memerlukan driver OpenGL yang kompatibel.

[Lihat tampilan versi 19 Desember 2026, hasil pengujian dan rencana kerja](../../docs/REVIEW-ARMv6-2026-12-19.md).

## Mencoba editor

Untuk Raspberry Pi 1 atau Zero generasi pertama, pilih artefak **wordcraft-lite-armv6-gnueabihf** pada run Classic GUI yang berhasil. Ekstrak ZIP di Raspberry Pi OS 32-bit dengan sesi grafis X11, lalu buka terminal di folder hasil ekstraksi.

```sh
chmod +x wordcraft-lite
./wordcraft-lite
```

Jika jendela gagal terbuka, periksa DISPLAY, libX11, libXcursor, libXi, libXrandr, libxkbcommon-x11 dan driver Mesa. Untuk diagnosis, coba `LIBGL_ALWAYS_SOFTWARE=1 ./wordcraft-lite`. Rendering software dapat meningkatkan pemakaian CPU dan RAM. Raspberry Pi OS Lite tanpa X11 belum dapat menampilkan jendela.

## Menggunakan editor

- Ketik di lembar putih. Ctrl+L menampilkan dan memfokuskan kolom File. Gunakan jalur lengkap seperti `/home/pi/Documents/surat.docx`. Setelah mengisi jalur pilih **Open text** atau tekan Ctrl+O untuk mengambil teks.
- Pilih font, ukuran, tebal, miring, garis bawah dan perataan. Semua berlaku untuk **seluruh draf**. Ctrl+B, Ctrl+I dan Ctrl+U tersedia saat kolom File tersembunyi. Untuk tampilan huruf yang sesuai, gunakan paket sistem `fonts-dejavu-core`. Bila font tidak tersedia, tampilan memakai huruf pengganti.
- Pilih persentase zoom di toolbar standar. Zoom hanya mengubah tampilan teks. Penggaris menunjukkan skala visual, bukan ukuran untuk mencetak. Menu View dapat menyembunyikan penggaris atau toolbar format.
- Ctrl+L lalu masukkan jalur tujuan **baru**. Pilih **Save copy** atau tekan Ctrl+S. Folder harus sudah ada. DOCX menyimpan format umum draf, TXT hanya teks. Jika penyimpanan gagal karena ruang habis, periksa kemungkinan keluaran parsial.
- Ctrl+N membuat draf kosong setelah perubahan disimpan. Ctrl+Z dan Ctrl+Y mengurungkan dan mengulangi pengetikan. Tools membuka hitungan kata. Table menyisipkan teks bertab tanpa membuat sel tabel.
- Lihat [matriks acuan Word 2002](../../docs/WORD-2002-CHECKLIST.md) untuk memeriksa fitur, prioritas dan keterbatasan.

## Batas dan pengujian

Gunakan dokumen uji tepercaya. Impor mengambil teks badan utama saja. Ekspor membuat dokumen baru tanpa mempertahankan gambar, tabel, header, footer atau gaya asli. Jika salinan DOCX dibuka lagi di Lite, yang diimpor tetap hanya teks. Periksa format dengan pembaca DOCX yang mendukungnya. Tidak tersedia pencetakan atau pratinjau tata letak. Batas draf 65.536 karakter, masukan TXT 256 KiB, paket DOCX 2 MiB. Batas berkas terkompresi tidak membatasi pemakaian memori saat didekompresi.

Lite memakai workspace Cargo dan Cargo.lock sendiri di `apps/wordcraft-lite` agar fitur renderer Glow tidak ikut masuk ke aplikasi WordCraft utama. Dari akar repo, bangun di PC Linux dengan `CARGO_TARGET_DIR=target cargo build --locked --manifest-path apps/wordcraft-lite/Cargo.toml`. Jalankan `cargo test` dengan argumen yang sama untuk memeriksa konversi dan perlindungan data. Versi egui dan craft-libs di `apps/wordcraft-lite/Cargo.toml` harus sama dengan yang dipakai di Cargo.toml akar. Jalur ARM memakai skrip gui-build.sh di image cross-rs sesuai workflow. Uji GUI desktop memakai Xvfb, Mesa, xdotool dan ImageMagick. Bandingkan teks yang disimpan dengan teks yang diketik. Hasil di PC dan QEMU tidak menentukan apakah jendela dapat berjalan pada GPU Pi atau RAM 256 MB.

Ikuti [protokol uji perangkat](../../docs/PORTING-ARMv6.md) untuk mencatat memori sebelum membuka aplikasi, saat mengetik, setelah mengimpor DOCX dan saat menyimpan. Jangan menyimpulkan dukungan minimum 256 MB dari ukuran executable.
