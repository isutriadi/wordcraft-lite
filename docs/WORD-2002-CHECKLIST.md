# WordCraft Lite dibandingkan dengan Word 2002 (Office XP)

**Pembaruan 24 Desember 2026.** Matriks ini tetap menjadi arsip pembanding. Fitur mode X11 langsung dipilih bertahap mengikuti [prioritas dan referensi antarmuka](PORTING-ARMv6.md) dengan [panduan perintah](../ports/armv6/GUI.md). Pada v0.9.0 mode ringan mendukung tebal dan garis bawah pada rentang teks, termasuk salin-tempel internal dan DOCX sederhana. Fitur pemformatan lain pada mode klasik tidak otomatis tersedia pada mode ringan.

Penilaian awal 19 Desember 2026 • [Panduan GUI](../ports/armv6/GUI.md) • [Target Raspberry Pi](PORTING-ARMv6.md)

Gunakan matriks ini saat memilih pekerjaan, menguji build dan mencatat kemajuan. Ruang lingkupnya editor Linux `apps/wordcraft-lite`. Fitur aplikasi WordCraft lengkap, CLI, Excel dan PowerPoint tidak masuk hitungan. [Katalog WordCraft utama](target-app-parity.md) membahas produk yang berbeda.

**Kesimpulan untuk pekerjaan kantor.** Versi pengembangan setelah v0.2.0 mengedit gaya per pilihan dan perataan per paragraf serta mempertahankan format dasar DOCX sederhana. Jika struktur dokumen tak didukung, impor dapat beralih ke teks badan saja. Untuk surat berkop, tabel anggaran atau dokumen yang harus dicetak sama persis, simpan sumber asli dan gunakan editor yang mempertahankan tata letak.

## Cara membaca

- **Ada** berarti tindakan dasar dapat dilakukan lewat GUI Lite. **Terbatas** berarti hanya sebagian alur yang tersedia. **Belum** berarti alur acuan tidak dapat diselesaikan. Tombol yang mirip bukan bukti kesetaraan.
- **P1** menunjang penyusunan, penyimpanan dan pencetakan surat serta laporan. **P2** menunjang dokumen panjang dan pekerjaan berulang. **P3** dievaluasi setelah kebutuhan utama dan batas memori terpenuhi. Prioritas ini usulan untuk proyek Lite.
- Setiap baris mewakili satu kemampuan atau kelompok perintah terkait. Ini sampel acuan, bukan inventaris semua perintah Word. Kelompok didasarkan pada pekerjaan pengguna sehingga letaknya bisa berbeda dari menu historis. Total tidak boleh diartikan sebagai persentase kesiapan atau penghematan RAM.
- Status berasal dari peninjauan [editor](../apps/wordcraft-lite/src/main.rs), [kontrol klasik](../apps/wordcraft-lite/src/classic.rs) dan [skrip uji](../ports/armv6/gui-smoke.sh). Kolom uji menjelaskan cara memeriksa kemampuan, termasuk tes yang belum dilakukan. Dukungan pada Pi fisik dicatat terpisah.

## Ringkasan

Versi v0.6.0 menambahkan FORMAT-06 dan FORMAT-07 setelah EDIT-06 dan EDIT-07 pada v0.5.0. [Panduan penggunaan](../ports/armv6/GUI.md) menjelaskan batas pencarian dan penggantian. [Tinjauan format seleksi](REVIEW-ARMv6-2026-12-19-selection.md) mencatat pengujian dan keterbatasan.

| Menu | Kelompok | Ada | Terbatas | Belum | P1 |
|---|---:|---:|---:|---:|---:|
| File | 14 | 2 | 2 | 10 | 9 |
| Edit | 9 | 6 | 1 | 2 | 7 |
| View | 11 | 1 | 6 | 4 | 8 |
| Insert | 12 | 0 | 1 | 11 | 5 |
| Format | 13 | 3 | 2 | 8 | 8 |
| Tools | 8 | 0 | 1 | 7 | 0 |
| Table | 9 | 0 | 0 | 9 | 7 |
| Window | 3 | 0 | 0 | 3 | 0 |
| Help | 2 | 0 | 1 | 1 | 0 |
| **Total** | 81 | 12 | 14 | 55 | 44 |

## File

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| FILE-01 | Dokumen kosong | Ada | P1 | Ctrl+N setelah simpan menghasilkan draf kosong. Draf yang diubah dilindungi. |
| FILE-02 | Dokumen dari templat DOT | Belum | P3 | Buat surat dari templat tanpa menimpa templat. |
| FILE-03 | Buka DOC 97–2002 | Belum | P2 | Buka surat biner DOC berisi tabel dan kop. |
| FILE-04 | Buka teks biasa | Terbatas | P1 | Buka TXT UTF-8. Uji CRLF dan karakter beraksen. Pilihan encoding lain belum ada. |
| FILE-05 | Buka RTF | Belum | P2 | Periksa gaya, tab dan paragraf dari berkas RTF. |
| FILE-06 | Simpan ke berkas aktif | Belum | P1 | Uji penyimpanan atomik dan pemulihan jika ruang habis. Saat ini hanya salinan baru. |
| FILE-07 | Simpan dengan nama lain | Ada | P1 | Ctrl+S membuka Save As. Pilih folder dan format TXT atau DOCX. Batal dengan Esc. Nama lama dilindungi. |
| FILE-08 | Daftar dokumen terakhir | Belum | P3 | Pilih berkas yang baru dibuka dan tangani berkas yang sudah dipindah. |
| FILE-09 | Properti dokumen | Belum | P3 | Ubah judul dan subjek, lalu buka kembali. |
| FILE-10 | Ukuran dan orientasi kertas | Belum | P1 | Uji A4 dan ukuran kustom F4 sesuai kertas lokal, tegak dan mendatar. |
| FILE-11 | Margin cetak | Belum | P1 | Ubah keempat margin dan ukur hasil cetak. |
| FILE-12 | Pratinjau cetak | Belum | P1 | Bandingkan jumlah halaman dan posisi akhir paragraf. |
| FILE-13 | Cetak | Belum | P1 | Cetak halaman terpilih dan dua salinan melalui CUPS. |
| FILE-14 | Keluar dengan perlindungan draf | Terbatas | P1 | Ubah teks kemudian tutup. Bisa membatalkan atau membuang. Simpan harus lewat editor. |

## Edit

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| EDIT-01 | Mengetik dan menghapus | Ada | P1 | Ketik, tekan Enter, hapus karakter dan gabungkan paragraf. |
| EDIT-02 | Pilih sebagian teks | Ada | P1 | Seret tetikus dan uji Shift dengan tombol arah. |
| EDIT-03 | Pilih semua | Ada | P1 | Pilih seluruh isi dengan Ctrl+A. |
| EDIT-04 | Potong, salin dan tempel | Terbatas | P1 | Uji Ctrl+X, C dan V. Hanya teks, tanpa gambar atau gaya sumber. |
| EDIT-05 | Urungkan dan ulangi | Ada | P1 | Uji Ctrl+Z dan Ctrl+Y pada teks dan format pilihan. Riwayat dibatasi sesuai ukuran draf. |
| EDIT-06 | Cari | Ada | P1 | Ctrl+F, F3, kembali ke awal dan Match case. Frasa literal dalam satu baris. |
| EDIT-07 | Ganti dan ganti semua | Ada | P1 | Ctrl+H, Alt+R atau Alt+A. Uji gaya campuran dan batalkan seluruh penggantian dengan Ctrl+Z. |
| EDIT-08 | Lompat ke halaman | Belum | P2 | Masukkan nomor halaman dan pindahkan kursor. |
| EDIT-09 | Tempel khusus | Belum | P3 | Pilih teks tanpa gaya dari beberapa format clipboard. |

## View

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| VIEW-01 | Bilah menu klasik | Ada | P1 | Kesembilan menu dapat dibuka dan urutannya mengikuti acuan. |
| VIEW-02 | Toolbar standar | Terbatas | P1 | Periksa ikon dokumen, clipboard dan undo. Cetak dan pemeriksa ejaan belum tersedia. |
| VIEW-03 | Toolbar pemformatan | Terbatas | P1 | Periksa jenis huruf, ukuran, B/I/U dan perataan. Periksa perubahan pada rentang pilihan dan paragraf aktif. |
| VIEW-04 | Penggaris horizontal | Terbatas | P1 | Sembunyikan dan tampilkan skala visual. Belum mengatur inden, tab atau ukuran cetak. |
| VIEW-05 | Penggaris vertikal | Belum | P3 | Ubah margin atas menggunakan penanda. |
| VIEW-06 | Tampilan penyuntingan biasa | Terbatas | P1 | Gulir satu area teks berkelanjutan. Belum ada pergantian mode tata letak. |
| VIEW-07 | Tampilan cetak per halaman | Belum | P1 | Pastikan batas halaman, kop dan kaki halaman mengikuti hasil cetak. |
| VIEW-08 | Perbesaran tampilan | Terbatas | P1 | Ubah 75–200%. Ukuran huruf dokumen tetap. Lebar lembar di layar belum diskalakan. |
| VIEW-09 | Bilah status | Terbatas | P1 | Periksa status perubahan, kata dan karakter. Posisi baris, bagian dan halaman belum ada. |
| VIEW-10 | Panel tugas | Belum | P3 | Buka panel gaya dan tutup kembali tanpa mengubah isi. |
| VIEW-11 | Peta dokumen dan kerangka | Belum | P2 | Jelajahi judul bertingkat dan pindah bagian. |

## Insert

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| INSERT-01 | Simbol | Terbatas | P2 | Sisipkan tanda derajat, butir atau garis panjang pada kursor. Belum ada katalog simbol. |
| INSERT-02 | Pemisah halaman | Belum | P1 | Teks setelah pemisah mulai pada halaman berikutnya. |
| INSERT-03 | Pemisah bagian | Belum | P1 | Ubah orientasi di bagian kedua saja. |
| INSERT-04 | Nomor halaman | Belum | P1 | Mulai ulang nomor halaman sesudah sampul. |
| INSERT-05 | Header dan footer | Belum | P1 | Uji kop surat, halaman pertama berbeda dan halaman berikutnya. |
| INSERT-06 | Gambar dari berkas | Belum | P1 | Pasang logo, ubah ukuran dan periksa rasio setelah buka ulang. |
| INSERT-07 | Kotak teks dan bentuk | Belum | P2 | Geser objek dan periksa pembungkusan teks. |
| INSERT-08 | Tautan dan penanda | Belum | P2 | Ikuti tautan ke penanda di halaman lain. |
| INSERT-09 | Tanggal, waktu dan field | Belum | P2 | Bandingkan tanggal tetap dan tanggal dinamis setelah buka ulang. |
| INSERT-10 | Catatan kaki dan akhir | Belum | P2 | Tambah dua catatan dan periksa penomoran ulang. |
| INSERT-11 | Daftar isi otomatis | Belum | P2 | Perbarui daftar setelah mengubah judul dan halaman. |
| INSERT-12 | Keterangan dan rujukan silang | Belum | P2 | Sisipkan tabel baru dan perbarui rujukan. |

## Format

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| FORMAT-01 | Jenis dan ukuran huruf | Terbatas | P1 | Pilih keluarga DejaVu dan ukuran. Uji properti DOCX. Per seleksi dengan tiga keluarga font dan daftar ukuran terbatas. |
| FORMAT-02 | Tebal, miring, garis bawah | Ada | P1 | Terapkan Ctrl+B, Ctrl+I dan Ctrl+U ke kata berbeda lalu buka kembali DOCX. |
| FORMAT-03 | Warna teks dan sorotan | Belum | P2 | Warnai dua rentang berbeda dan buka kembali. |
| FORMAT-04 | Superskrip dan subskrip | Belum | P2 | Simpan contoh pangkat serta rumus kimia sederhana. |
| FORMAT-05 | Perataan paragraf | Terbatas | P1 | Kiri, tengah dan kanan per paragraf. Belum ada rata kiri-kanan. |
| FORMAT-06 | Inden baris pertama dan gantung | Ada | P1 | Ctrl+Shift+P membuka Paragraph. Uji inden kiri, kanan, baris pertama dan gantung pada paragraf panjang serta setelah buka ulang DOCX. |
| FORMAT-07 | Spasi baris dan paragraf | Ada | P1 | Spasi tunggal, 1,5 dan ganda serta Before dan After dalam poin. Uji Undo dan penyimpanan ulang DOCX. |
| FORMAT-08 | Tab dan titik pemandu | Belum | P1 | Ratakan nominal di kanan dengan titik penghubung. |
| FORMAT-09 | Daftar butir dan penomoran | Belum | P1 | Enter meneruskan nomor, Tab mengubah tingkat. Karakter butir manual tidak dihitung. |
| FORMAT-10 | Gaya paragraf dan karakter | Belum | P1 | Ubah gaya judul dan perbarui semua judul terkait. |
| FORMAT-11 | Kolom teks | Belum | P2 | Susun dua kolom pada satu bagian. |
| FORMAT-12 | Garis tepi dan arsiran | Belum | P2 | Tambahkan batas bawah kop dan arsiran paragraf. |
| FORMAT-13 | Salin format | Belum | P2 | Terapkan gaya sumber ke seleksi lain tanpa mengganti isinya. |

## Tools

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| TOOLS-01 | Hitung kata | Terbatas | P2 | Hitung kata dengan pemisah spasi putih, karakter dan paragraf. Belum menghitung seleksi. |
| TOOLS-02 | Pemeriksaan ejaan | Belum | P2 | Tandai kesalahan dan beri pilihan koreksi secara luring. |
| TOOLS-03 | Koreksi otomatis | Belum | P2 | Ubah singkatan yang ditetapkan dan uji pembatalan. |
| TOOLS-04 | Surat massal | Belum | P2 | Gabungkan satu templat dengan tiga data penerima. |
| TOOLS-05 | Amplop dan label | Belum | P3 | Periksa posisi alamat dan tata letak label. |
| TOOLS-06 | Komentar dan pelacakan perubahan | Belum | P2 | Sisipkan komentar lalu terima atau tolak dua revisi. |
| TOOLS-07 | Bandingkan dokumen | Belum | P3 | Buka dua versi, periksa beda dan pertahankan sumber. |
| TOOLS-08 | Makro | Belum | P3 | Evaluasi kebutuhan otomasi secara terpisah. Jangan mengeksekusi makro dari dokumen uji. |

## Table

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| TABLE-01 | Buat tabel dengan sel | Belum | P1 | Buat kisi 3 × 4 dengan sel yang dapat diedit. Teks bertab di Lite bukan tabel. |
| TABLE-02 | Tambah dan hapus baris atau kolom | Belum | P1 | Sisipkan baris di tengah tanpa menggeser isi antar kolom. |
| TABLE-03 | Gabung dan pecah sel | Belum | P1 | Gabung judul dua kolom lalu pecah kembali. |
| TABLE-04 | Lebar kolom dan tinggi baris | Belum | P1 | Atur ukuran manual lalu uji penyesuaian isi otomatis. |
| TABLE-05 | Garis dan warna sel | Belum | P1 | Pertahankan garis luar dan arsiran judul. |
| TABLE-06 | Kepala tabel berulang | Belum | P1 | Periksa kepala tabel pada halaman kedua dan ketiga. |
| TABLE-07 | Baris lintas halaman | Belum | P1 | Bandingkan opsi izinkan dan larang baris terbelah. |
| TABLE-08 | Urutkan dan hitung | Belum | P2 | Urutkan nominal lalu hitung total kolom. |
| TABLE-09 | Konversi teks dan tabel | Belum | P2 | Ubah teks bertab menjadi sel nyata lalu kembalikan ke teks. |

## Window

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| WINDOW-01 | Beberapa dokumen | Belum | P2 | Buka dua dokumen bersamaan dan pindah tanpa kehilangan posisi. |
| WINDOW-02 | Jendela kedua untuk dokumen yang sama | Belum | P3 | Pastikan kedua tampilan mengikuti perubahan yang sama. |
| WINDOW-03 | Bagi tampilan | Belum | P3 | Tampilkan awal dan akhir dokumen secara bersamaan. |

## Help

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| HELP-01 | Bantuan penggunaan | Terbatas | P2 | Buka petunjuk singkat pintasan dan batas impor. Belum dapat mencari topik. |
| HELP-02 | Informasi versi | Belum | P3 | Tampilkan versi dan arsitektur build tanpa akses jaringan. |

## Acuan tampilan

1. Pada jendela 780 × 540, pertahankan urutan File, Edit, View, Insert, Format, Tools, Table, Window dan Help. Utamakan perintah yang dapat dijalankan. Hindari tombol kosong untuk fitur yang masih direncanakan.
2. Letakkan toolbar berkas dan penyuntingan di atas toolbar pemformatan. Periksa petunjuk ikon, operasi keyboard, warna seleksi, keterbacaan teks dan fokus saat kembali dari menu.
3. Letakkan penggaris di atas bidang putih dengan latar abu-abu. Jangan gunakan penggaris draf sebagai ukuran fisik. Sebelum mengklaim tata letak cetak, ukur hasil PDF atau kertas terhadap ukuran dan margin yang ditetapkan.
4. Tampilkan status perubahan dan hitungan di bawah. Untuk uji layar kecil, pastikan menu, bidang teks dan tombol simpan tetap terjangkau di 800 × 600.

### Ikon dan memori

[Ikon toolbar](../apps/wordcraft-lite/src/icons.rs) digambar khusus untuk Lite. Setiap ikon memakai 16 baris integer 64-bit. Setiap piksel memilih satu dari 16 entri palet dengan empat bit. Indeks nol transparan. Sembilan pola memakai 9 × 128 = 1.152 byte data pola. Redo mencerminkan Undo saat digambar. Rentang piksel sewarna yang bersebelahan dalam satu baris digabung sebelum digambar. Angka tersebut tidak mencakup palet, perintah gambar, geometri, cache font, driver atau RAM proses. Ukur beban menggambar dan memori di Pi sebelum menyimpulkan dampak optimasi. Desain ini dipilih untuk Lite tanpa mengasumsikan implementasi internal Office XP.

## Prioritas lanjutan

Lihat [urutan enam tahap dan kriteria penerimaan](REVIEW-ARMv6-2026-12-19.md#urutan-pengembangan-yang-disarankan). Dialog Open dan Save As tersedia sejak v0.4.0. Find dan Replace tersedia sejak v0.5.0. Inden dan spasi tersedia sejak v0.6.0. Berikutnya uji ukuran A4 dan F4, orientasi serta margin. Ukur memori sejak awal dan ulangi pada setiap tahap.

Pertahankan ID saat memperbarui baris. Jika menambah kelompok, gunakan nomor baru di akhir bagian. Perbarui ringkasan dan sertakan bukti commit, berkas uji atau run CI. Jangan menaikkan status berdasarkan jumlah ikon atau hasil build saja.

## Rujukan historis

- [Effective Executive’s Guide to Word 2002](https://rlmc.edu.pk/themes/images/gallery/library/books/Computer%20books/Effective%20executive%27s%20Guide%20to%20Word%202002.pdf) membahas susunan jendela, opsi satu atau dua toolbar, penggaris, pengaturan halaman dan referensi. Lihat khususnya ilustrasi 1-9 dan 1-10.
- [Word 2002 From A to Z](https://stephenlnelson.com/wp-content/uploads/wordatoz.pdf) memuat entri perintah menurut abjad, termasuk pengaturan teks, jendela, surat massal dan tabel.
- [Word 2002 dalam In and Out of the Classroom with Office XP](https://lahdr.utep.edu/training/Trainers/MSOffice/Word/Handouts/wordxp.pdf) menjelaskan panel tugas, ulasan dan kolaborasi.
- [Word 2002 – Tables](https://schoolnet.org.za/PILAfrica/en/skill/word2002/word02.table.htm) menjadi rujukan tambahan untuk pekerjaan dengan sel, baris dan kolom.

Dukungan DOCX, Linux ARMv6, CUPS dan batas memori adalah persyaratan atau pilihan teknis Lite. Rujukan historis dipakai untuk membandingkan perilaku dan susunan kontrol saja.
