# Uji mesin dokumen pada ARMv6

Tahap pertama dari [rencana porting](../../docs/PORTING-ARMv6.md). Program ini memakai model dokumen dan pembaca serta penulis DOCX WordCraft. Contoh ini berjalan tanpa membuka jendela. Editor dengan antarmuka klasik kini tersedia terpisah di `apps/wordcraft-lite`. Baca [panduan GUI](GUI.md) untuk mencobanya. Contoh ini tetap mengekspor teks tanpa format dan tidak mengukur latensi mengetik.

## Pemeriksaan di PC Linux

Gunakan Rust sesuai workspace (minimal 1.95), Cargo dan akses ke dependensi yang dikunci di Cargo.lock. Jalankan dari akar repo.

```sh
sh ports/armv6/build.sh host
sh ports/armv6/test.sh "target/$(rustc -vV | sed -n 's/^host: //p')/release/examples/lite_docx"
```

Jika CARGO_TARGET_DIR diatur, gunakan jalur yang dicetak skrip build. Skrip pengujian sengaja memicu tiga kegagalan setelah uji teks. Periksa baris PASS dan status keluar.

## Kompilasi silang di PC

Pasang binutils dan GCC hard-float yang memakai sysroot serta pustaka startup Raspberry Pi OS ARMv6. GCC armhf dengan pustaka ARMv7 dapat menghasilkan berkas yang gagal saat dijalankan. PI_CC harus menunjuk ke executable atau wrapper yang meneruskan semua argumen ke compiler. Ganti jalur di bawah sesuai instalasi.

```sh
rustup target add arm-unknown-linux-gnueabihf
PI_CC=/opt/pi/bin/arm-linux-gnueabihf-gcc sh ports/armv6/build.sh armv6
```

Pemeriksaan atribut ELF hanya menyaring ketidakcocokan yang tampak. Salin executable yang dicetak dan test.sh ke folder yang sama pada Pi. Di folder itu jalankan

```sh
uname -m
grep -E 'MemTotal|MemAvailable|SwapFree' /proc/meminfo
sh test.sh ./lite_docx
```

Periksa hasil pengujian di Pi ARMv6 256 MB lalu ulangi pada 512 MB. VmHWM merupakan puncak RSS kumulatif satu proses. VmRSS yang dicetak setelah operasi dapat lebih kecil dari puncaknya. Tiga ukuran data dalam check menggunakan proses yang sama. Pengukuran ini hanya untuk mesin dokumen. Catat juga memori sistem dan swap selama pengujian.

## Batas percobaan

Gunakan hanya data uji sintetis tepercaya. Batas input 2 MiB tidak membatasi ukuran setelah dekompresi. Perintah `export` membuat DOCX baru dari teks UTF-8. Perintah `extract` hanya mengambil teks badan dokumen. Format, gambar dan tata letak tidak dipertahankan. Kedua perintah menolak tujuan yang sudah ada. Jika penyimpanan gagal, periksa kemungkinan keluaran parsial.
