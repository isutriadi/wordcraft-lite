# WordCraft Lite dengan tampilan klasik

Ini editor draf X11 untuk Linux. Aplikasi memakai Rust, eframe dengan renderer Glow, wordcraft-doc dan wordcraft-docx. Editor terpisah dari aplikasi desktop lengkap sehingga tidak perlu memuat ribbon, server otomasi, pemeriksa ejaan atau mesin tata letak cetak. Glow tetap memerlukan driver OpenGL yang kompatibel.

## Mencoba editor

Untuk Raspberry Pi 1 atau Zero generasi pertama, pilih artefak **wordcraft-lite-armv6-gnueabihf** pada run Classic GUI yang berhasil. Ekstrak ZIP di Raspberry Pi OS 32-bit dengan sesi grafis X11, lalu buka terminal di folder hasil ekstraksi.

```sh
chmod +x wordcraft-lite
./wordcraft-lite
```

Jika jendela gagal terbuka, periksa DISPLAY, libX11, libXcursor, libXi, libXrandr, libxkbcommon-x11 dan driver Mesa. Untuk diagnosis, coba `LIBGL_ALWAYS_SOFTWARE=1 ./wordcraft-lite`. Rendering software dapat meningkatkan pemakaian CPU dan RAM. Raspberry Pi OS Lite tanpa X11 belum dapat menampilkan jendela.

1. Ketik di halaman putih. Gunakan A− dan A+ untuk mengatur tampilan. Ukuran ini tidak disimpan dalam dokumen.
2. Untuk membuka berkas, isi kolom File dengan jalur lengkap lalu pilih Open text atau Ctrl+O. Contoh jalur adalah `/home/pi/Documents/surat.docx`. Folder harus sudah ada.
3. Untuk menyimpan, isi kolom File dengan nama **baru** berakhiran .txt atau .docx. Pilih Save copy atau Ctrl+S. File yang sudah ada tidak ditimpa. Jika penyimpanan terputus, periksa keluaran parsial.
4. Ctrl+N membuat draf kosong setelah perubahan disimpan. Ctrl+L memindahkan fokus ke kolom File saat toolbar terlihat. Ctrl+Z membatalkan pengetikan di area teks.

## Batas dan pengujian

Gunakan dokumen uji tepercaya. Impor mengambil teks badan utama saja. Ekspor membuat dokumen teks baru tanpa mempertahankan gambar, tabel, header, footer atau gaya asli. Tidak tersedia pencetakan atau pratinjau tata letak. Batas draf 65.536 karakter, masukan TXT 256 KiB, paket DOCX 2 MiB. Batas berkas terkompresi tidak membatasi pemakaian memori saat didekompresi.

Dari akar repo, bangun di PC Linux dengan `cargo build --locked -p wordcraft-lite`. Jalankan `cargo test --locked -p wordcraft-lite` untuk memeriksa konversi dan perlindungan data. Jalur ARM memakai skrip gui-build.sh di image cross-rs sesuai workflow. Uji GUI desktop memakai Xvfb, Mesa, xdotool dan ImageMagick. Bandingkan teks yang disimpan dengan teks yang diketik. Hasil di PC dan QEMU tidak menentukan apakah jendela dapat berjalan pada GPU Pi atau RAM 256 MB.

Ikuti [protokol uji perangkat](../../docs/PORTING-ARMv6.md) untuk mencatat memori sebelum membuka aplikasi, saat mengetik, setelah mengimpor DOCX dan saat menyimpan. Jangan menyimpulkan dukungan minimum 256 MB dari ukuran executable.
