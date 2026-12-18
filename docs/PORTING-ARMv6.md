# WordCraft Lite untuk Raspberry Pi ARMv6

Catatan awal • 18 Desember 2026 • [Versi sebelum porting](https://github.com/isutriadi/wordcraft-lite/commit/7ba58e890c8dbc48b57de9e65a140de6851d90c4)

## Keputusan bersama

- Sasaran minimum adalah Raspberry Pi ARMv6 dengan **RAM fisik 256 MB untuk seluruh sistem**. Ulangi pengujian pada 512 MB. Uji satu aplikasi aktif dahulu.
- Gunakan tampilan klasik seperti Office XP. Susun bilah menu, toolbar ringkas, area kerja dan bilah status. Utamakan pintasan keyboard, kontras dan kontrol yang tetap terbaca. Gunakan desain dan ikon orisinal.
- WordCraft dikerjakan lebih dahulu. GridCraft dan DeckCraft masih pada tahap pencatatan. Jangan menganggap ketiga aplikasi sudah mendukung ARMv6.
- Pertahankan fungsi dokumen yang penting. Tentukan pengurangan fitur dari hasil pengukuran. Angka penghematan RAM dan jumlah fitur yang pernah diusulkan masih perkiraan.

## Langkah pertama untuk WordCraft

1. Pisahkan uji baca dan tulis DOCX memakai `wordcraft-doc` dan `wordcraft-docx` dari GUI dan GPU. Periksa dependensi transitif dan hasil kompilasi ARMv6.
2. Buat editor draf klasik. Tampilkan peringatan jika impor hanya mengambil teks. Ekspor ke berkas baru agar dokumen asli tetap utuh.
3. Prioritaskan format paragraf, tabel lintas halaman, kop surat, nomor halaman, ukuran A4/F4 dan pratinjau cetak. Bandingkan tata letak sebelum dan sesudah simpan.
4. Uji surat satu halaman, laporan 10 halaman, dokumen 100 halaman dan tabel dengan logo. Ukur latensi mengetik dan lonjakan memori saat simpan.

## Rancangan teknis yang perlu diuji

Gunakan Raspberry Pi OS 32-bit dengan X11 ringan sebagai kandidat awal. Kompilasi silang dari PC dengan target Rust `arm-unknown-linux-gnueabihf` dan pustaka sistem dari Raspberry Pi OS ARMv6. Pastikan linker serta seluruh pustaka native cocok dengan ARMv6 dan VFP. Hindari asumsi ARMv7, NEON, ARM64 atau GPU modern. Periksa hasil dengan `file` dan `readelf -A`, lalu jalankan di perangkat asli.

Batasi cache dan pekerjaan latar belakang. Pisahkan fitur yang jarang digunakan bila terbukti bermanfaat. Pertahankan jalur build utama selama eksperimen. Jangan menimpa berkas sumber saat menguji konversi.

## Cara melanjutkan

Pada titik awal ini belum ada hasil build atau benchmark ARMv6. Periksa riwayat commit setelah versi acuan dan baca AGENTS.md. Catat setiap percobaan berikutnya dengan format di bawah. Gunakan dokumen uji sintetis tanpa data pribadi.

| Data | Yang dicatat |
|---|---|
| Versi | Tanggal, commit, perintah build, toolchain dan hasil |
| Perangkat | Model Pi, RAM, OS, alokasi GPU, resolusi, desktop dan swap |
| Beban | Dokumen, ukuran, operasi dan hasil pemeriksaan isi |
| Memori | MemAvailable sebelum dan saat uji, VmRSS, VmHWM, proses pembantu dan aktivitas swap |
| Respons | Waktu mulai, buka, edit dan simpan, minimal tiga pengulangan |
| Kesimpulan | Kegagalan, perubahan yang diukur dan langkah berikutnya |

Periksa `/proc/meminfo`, `/proc/<pid>/status` dan `vmstat 1`. Catat proses yang hidup bersamaan. Target minimum baru terverifikasi setelah alur utama berjalan pada Pi 256 MB tanpa kehilangan data, kehabisan memori atau ketergantungan pada swap yang terus aktif.

## Catatan terkait

- [wordcraft-lite](https://github.com/isutriadi/wordcraft-lite/blob/main/docs/PORTING-ARMv6.md)
- [gridcraft-lite](https://github.com/isutriadi/gridcraft-lite/blob/main/docs/PORTING-ARMv6.md)
- [deckcraft-lite](https://github.com/isutriadi/deckcraft-lite/blob/main/docs/PORTING-ARMv6.md)
