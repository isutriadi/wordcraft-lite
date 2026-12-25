# WordCraft Lite untuk Raspberry Pi ARMv6

Catatan awal • 18 Desember 2026 • [Versi sebelum porting](https://github.com/isutriadi/wordcraft-lite/commit/7ba58e890c8dbc48b57de9e65a140de6851d90c4)

**[Tinjauan 19 Desember 2026](REVIEW-ARMv6-2026-12-19.md)** memuat tangkapan layar, hasil pengujian GUI klasik dan enam tahap pengembangan berikutnya. Bagian awal di bawah mencatat kondisi pada 18 Desember.

## 24 Desember 2026 • Mode halaman v0.10.0

Arah berubah: tampilan mengikuti Office XP mulai v0.17.0 (sebelumnya Office 98), sedangkan kemampuan mengikuti WordCraft desktop yang diturunkan untuk Raspberry Pi 1 Model B. Mode halaman memakai mesin dokumen, tata letak dan perender WordCraft yang sama, tetapi menggambar dengan CPU dan mengirim hasilnya langsung ke X11. OpenGL, egui dan winit tidak dipakai. Mode ini menjadi bawaan. Mode ringan v0.7.0 sampai v0.9.0 tetap tersedia dengan `--direct`.

Pilihan rancangan untuk satu inti ARM1176:

- Program tidur sampai ada peristiwa X11. Tidak ada pewaktu, kursor berkedip atau penyimpanan berkala.
- Setelah huruf diketik, hanya bagian baris sejak huruf yang berubah yang digambar ulang dan dikirim. Bilah status mengirim kotak yang isinya berubah saja.
- Pada mesin satu inti, perender tidak membuat utas pekerja. Sebelumnya utas utama berputar menunggu utas itu.
- Pemeriksaan ejaan mati saat program dibuka dan dapat dinyalakan dari menu Tools.
- Pengunduh paket bahasa dan font tidak ikut dibangun.

Pengukuran di mesin pengembang dengan build ARMv6 musl statis (`opt-level=s`), dijalankan dengan QEMU ARM1176 pada satu inti dan layar Xvfb 16-bit:

| Pengamatan | Hasil |
| --- | --- |
| Ukuran biner tanpa simbol | 49,5 MB, termasuk sekitar 5,5 MB font |
| RSS dengan surat pendek | 53 MB |
| RSS setelah tabel, simpan, buka ulang dan ekspor PDF | 80 MB (50 MB memori anonim) |
| CPU per huruf | sekitar 17 sampai 21 ms |
| CPU per huruf, build x86 pada satu inti | dari sekitar 5 ms menjadi 1 ms |
| CPU selama 2 detik diam | paling banyak 20 ms |

Angka QEMU bukan angka Pi. RSS QEMU memuat emulatornya, dan kecepatannya mengikuti mesin pengembang. **Mode ini belum pernah dijalankan pada Pi fisik.** RAM 256 MB juga belum diuji.

Yang perlu dicatat di Pi 1 Model B: waktu sampai jendela muncul, jeda saat mengetik satu paragraf, CPU selama 30 detik diam, RSS dan `MemAvailable` sesudah membuka DOCX beberapa halaman, serta waktu ekspor PDF. Bandingkan dengan `--direct` pada dokumen yang sama. Jika pengetikan tertinggal, ulangi pada jendela 800 × 600 dan perbesaran 100%, lalu coba build dengan `opt-level=3`.

## Prioritas 24 Desember 2026 • Draf X11 langsung

Prioritas sekarang adalah kecepatan mengetik pada kelas perangkat akhir 1990-an. Tampilannya mengikuti Office XP mulai v0.17.0. Matriks Word 2002 tetap tersedia sebagai catatan pembanding. Anggaran perangkat masih 256 MB untuk seluruh sistem. Pengaturan halaman ditunda sampai respons editor terukur di perangkat.

Pada Alpine armhf 3.25.1, v0.6.1 berhasil menampilkan editor dan menerima input, tetapi pengetikan sangat lambat. Satu sampel top menunjukkan CPU proses 95% dan RSS 93.676 KiB. Sampel free terpisah menunjukkan MemAvailable 337 MiB dari 426 MiB, swap terpakai 0 MiB. Peringatan DRI3 muncul. Data ini belum membuktikan penyebab atau memberi angka CPU saat diam.

Mulai v0.7.0 jalur ARM bawaan menggunakan X11 langsung lewat x11rb. Mode ini menunggu peristiwa X11, menggabungkan hingga 64 peristiwa per putaran, dan memperbarui baris tampilan yang berubah. Ulangi pengujian dengan --classic sebagai kontrol. Catat RSS, CPU selama 30 detik diam dan saat mengetik satu paragraf, jeda sampai huruf muncul, karakter hilang dan hasil buka ulang. Periksa pada RAM fisik 256 MB dan 512 MB. Jangan menggunakan RSS QEMU sebagai RSS aplikasi di Pi.

### Hasil Pi fisik dan arah v0.8.0

Pada 24 Desember 2026 pengguna mengonfirmasi pengetikan v0.7.0 lancar. Dalam satu sampel top saat terminal berada di depan, proses wc7 memakai RSS 2.876 KiB (2,81 MiB) dengan CPU 0%. Sampel ini tidak mengukur beban saat mengetik, memori Xorg atau puncak saat membaca DOCX. Pengujian pada RAM fisik 256 MB tetap diperlukan.

Pertahankan X11 langsung sebagai jalur utama. Untuk antarmuka gunakan susunan menu, bilah alat, penggaris dan status pada [panduan Word 98, bagian Viewing the Word Window](https://vintageapple.org/macbooks/pdf/Microsoft_Office_98_at_a_Glance_Macintosh_Edition_1998.pdf#page=71) sebagai referensi fungsi. Semua ikon digambar sendiri. Gunakan palet RGB565 dan uji visual 16-bit serta 24-bit. Jangan tambahkan PNG atau JPG sebagai ikon.

1. Tahap v0.8.0 mencakup bilah perintah, hitung kata, penggaris kolom dan ukuran huruf layar. Ulangi uji ketik, diam, buka dan simpan seperti pada versi pembanding.
2. Tahap v0.9.0 menambah tebal dan garis bawah per seleksi. Lihat [panduan pengujian](../ports/armv6/GUI.md).
3. Lanjutkan dengan pilihan font dokumen, ukuran dalam poin, miring dan perataan paragraf. Periksa dukungan font pada X11 minimal sebelum menampilkan kontrol.
4. Pertimbangkan margin dan ukuran kertas sesudah pengukuran pada kedua kapasitas RAM. Penggaris kolom sekarang belum menyatakan ukuran cetak.

### Pengamatan v0.8.0 dan pengujian v0.9.0

Pada 24 Desember 2026, foto perangkat memperlihatkan v0.8.0 menampilkan 25 karakter, empat kata, dan lebar sel 10 piksel. Proses wc8 menunjukkan RSS 3.000 KiB (sekitar 2,93 MiB) serta CPU 0% pada satu sampel. Angka ini bukan hasil pengukuran puncak memori atau pengetikan terus-menerus.

Mode X11 v0.9.0 menyimpan dua penanda dalam satu bita per karakter (64 KiB untuk 65.536 karakter sebelum kapasitas cadangan, riwayat dan clipboard). Perubahan format dalam riwayat hanya memuat penanda pada rentang terkait. Format dokumen WordCraft dibuat kembali ketika menyimpan. Ikon B dan U dibuat langsung dengan pola orisinal 16 × 16 dan palet yang sama dengan ikon terdahulu.

Bandingkan dengan v0.8.0 pada perangkat yang sama. Uji pengetikan sambil mengaktifkan dan menonaktifkan format, seleksi mundur, undo dan redo, penyalinan teks campuran, buka ulang DOCX dan ekspor TXT. Catat CPU saat diam, respons saat mengetik, RSS dan puncak saat menyimpan. Lanjutkan dukungan huruf miring setelah pengujian.

## Keputusan awal

- Sasaran minimum adalah Raspberry Pi ARMv6 dengan **RAM fisik 256 MB untuk seluruh sistem**. Ulangi pengujian pada 512 MB. Uji satu aplikasi aktif dahulu.
- Mode klasik dengan pemformatan tetap tersedia melalui --classic. Susun bilah menu, toolbar ringkas, area kerja dan bilah status. Utamakan pintasan keyboard, kontras dan kontrol yang tetap terbaca. Gunakan desain dan ikon orisinal.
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

- [wordcraft-lite](PORTING-ARMv6.md) (dokumen ini)
- [gridcraft-lite](https://github.com/isutriadi/gridcraft-lite/blob/main/docs/PORTING-ARMv6.md)
- [deckcraft-lite](https://github.com/isutriadi/deckcraft-lite/blob/main/docs/PORTING-ARMv6.md)

## 19 Desember 2026 • GUI draf pertama

Cabang `port/armv6-classic-gui` menambahkan paket `wordcraft-lite`. Baca [cara menjalankan dan batas editor](../ports/armv6/GUI.md). Gunakan target GNU hard-float untuk GUI, terpisah dari jalur CLI musl. Perubahan belum menggantikan desktop utama.

Pada [pengujian awal](https://github.com/isutriadi/wordcraft-lite/actions/runs/50422157582) berkas ELF memiliki atribut ARMv6, VFPv2 dan ABI hard-float. Pengujian mesin dokumen di QEMU ARM1176 memeriksa simpan salinan DOCX, baca kembali, penolakan penimpaan serta perlindungan draf. Jendela diuji di Linux x86_64 dengan Xvfb dan Mesa software GL. Skrip mengetik dua baris, menyimpan, membandingkan hasil per byte dan menangkap layar. VmRSS dan VmHWM proses masing-masing 122.476 KiB (119,6 MiB) pada sampel desktop debug ini. Sesudah kontrol klasik ditambahkan, angka sampel yang sama menjadi 127.428 KiB (sekitar 124,4 MiB) di commit 5660b64. Rinciannya ada di [tinjauan 19 Desember](REVIEW-ARMv6-2026-12-19.md#bukti-pengujian-pada-5660b64).

Belum ada hasil pengujian jendela dengan driver grafis Raspberry Pi. Prioritas berikutnya adalah mengukur RAM sistem, batas GPU dan latensi input di Pi 256 MB serta memastikan data hasil impor tetap aman. Ukur kembali dengan dokumen uji beberapa ukuran sebelum mengembangkan dukungan tata letak.

## Acuan versi klasik v0.2.0

Gunakan [matriks Word 2002](WORD-2002-CHECKLIST.md) untuk menilai kemampuan GUI Lite dan [panduan editor](../ports/armv6/GUI.md) untuk mencobanya. Sejak revisi toolbar, keterangan sebelumnya tentang ekspor teks saja berlaku untuk prototipe awal. Versi ini menuliskan satu format umum ke salinan DOCX. Impor tetap mengambil teks tanpa gaya.

Versi ini diterbitkan sebagai prarilis [v0.2.0](https://github.com/isutriadi/wordcraft-lite/releases/tag/v0.2.0) dari commit c49f4b5. Prarilis [v0.1.0](https://github.com/isutriadi/wordcraft-lite/releases/tag/v0.1.0) berisi CLI dan alat uji DOCX musl tanpa GUI. Cara penerbitan kedua jalur ada di [RELEASE.md](../ports/armv6/RELEASE.md).

## Versi pengembangan sesudah v0.2.0

Baca [tinjauan format per seleksi dan per paragraf](REVIEW-ARMv6-2026-12-19-selection.md) untuk hasil pengujian terbaru. Dokumen teks sederhana kini dapat dibuka kembali dengan format dasar. Pengukuran pada Raspberry Pi fisik masih diperlukan.

## Dialog berkas v0.4.0

Gunakan [Open dan Save As](../ports/armv6/GUI.md) untuk menelusuri folder tanpa pustaka GUI tambahan. Penelusuran membatasi daftar ke 1.024 entri dan menggunakan kembali ikon 4 bit. Ukur waktu membuka folder dan memori pada Pi. Ambil build di [Releases](https://github.com/isutriadi/wordcraft-lite/releases) karena artefak sementara dibersihkan setelah verifikasi.

## Pencarian dan penggantian v0.5.0

[Find dan Replace](../apps/wordcraft-lite/src/rich/search.rs) memakai indeks karakter Unicode dan memproses hasil berurutan tanpa menyimpan daftar semua kecocokan. Pencarian tanpa membedakan kapitalisasi membuat teks huruf kecil sementara. Replace All menghitung panjang akhir sebelum mengubah draf, membangun teks dan gaya baru lalu menyimpan satu keadaan untuk Undo. Tidak ada dependensi baru.

Uji unit mencakup perulangan pencarian, kapitalisasi, Unicode, format campuran, DOCX, Undo dan Redo, penghapusan dan batas draf. Uji X11 menyimpan kembali DOCX setelah Replace dan Replace All serta memeriksa XML setelah Undo. Untuk pengujian Pi 256 MB, catat memori saat mengganti banyak kecocokan pendek, termasuk saat hasil mendekati batas 65.536 karakter. Uji QEMU dan X11 tidak memvalidasi RAM perangkat.

## Paragraf v0.6.0 • 22 Desember 2026

[Dialog Paragraph](../apps/wordcraft-lite/src/rich/paragraph.rs) menyimpan inden bertanda dan jarak dalam satuan 1/20 pt, serta kelipatan baris dalam satuan 1/240 baris. [Tata letak draf](../apps/wordcraft-lite/src/rich/flow.rs) menghitung lebar baris pertama secara terpisah jika ada inden khusus. Editor menggunakan kembali baris hasil tata letak tanpa menambah tab atau spasi ke teks. Batas riwayat 2 MiB per arah ikut memperhitungkan data paragraf. Tidak ada dependensi baru.

Uji unit membandingkan posisi baris terbungkus dan jumlah karakter, memeriksa format campuran, pemisahan serta penggabungan paragraf, lalu menguji DOCX dan riwayat. Uji X11 menerapkan inden gantung 18 pt dan spasi 1,5, membatalkan perubahan lanjutan, memeriksa XML hasil simpan lalu membuka dan menyimpan ulang DOCX. [Panduan GUI](../ports/armv6/GUI.md) memuat batas format.

Pada Pi fisik, ukur memori puncak dan respons mengetik pada naskah panjang dengan banyak paragraf pendek dan inden berbeda. Ulangi setelah Undo dan Redo. Tahap berikutnya adalah pengaturan kertas A4 dan F4, orientasi serta margin. Pisahkan pengaturan halaman dari penggaris visual pada mode draf.

## Alpine Linux armhf • 24 Desember 2026

Perangkat uji melaporkan armv6l, Alpine Linux 3.25.1 dan /lib/ld-musl-armhf.so.1. Paket GUI GNU v0.6.0 memiliki izin eksekusi tetapi ash melaporkan not found. Dukungan ARMv6 pada CPU saja tidak menentukan kompatibilitas pemuat ELF. Gunakan paket GUI musleabihf di Alpine.

Build musl menggunakan target arm-unknown-linux-musleabihf, ARM1176JZF-S dan VFPv2 dengan pustaka dinamis agar X11 dan OpenGL dapat dimuat. Workflow memeriksa atribut ELF, pemuat, uji unit, startup, pengetikan dan penyimpanan melalui QEMU ARM1176 serta Xvfb dengan pustaka Alpine 3.23 armhf. Uji emulasi tidak menetapkan kompatibilitas driver grafis atau penggunaan RAM di Pi fisik. Ulangi pada perangkat 256 MB dan 512 MB sesuai [panduan GUI](../ports/armv6/GUI.md).
