# WordCraft Lite dibandingkan dengan Word 2002 (Office XP)

**Pembaruan v0.10.0.** Status di bawah menilai [mode halaman](../ports/armv6/GUI.md#mode-halaman-mulai-v0100), mode bawaan sejak v0.10.0. Mode draf X11 langsung (`--direct`) dan mode klasik (`--classic`) memiliki kemampuan yang lebih sedikit. "Ada" berarti perintahnya tersedia dan memakai mesin dokumen WordCraft, belum berarti sudah diuji di Pi fisik.

**Pembaruan 24 Desember 2026.** Matriks ini tetap menjadi arsip pembanding. Fitur mode X11 langsung dipilih bertahap mengikuti [prioritas dan referensi antarmuka](PORTING-ARMv6.md) dengan [panduan perintah](../ports/armv6/GUI.md). Pada v0.9.0 mode ringan mendukung tebal dan garis bawah pada rentang teks, termasuk salin-tempel internal dan DOCX sederhana. Fitur pemformatan lain pada mode klasik tidak otomatis tersedia pada mode ringan.

Penilaian awal 19 Desember 2026 • [Panduan GUI](../ports/armv6/GUI.md) • [Target Raspberry Pi](PORTING-ARMv6.md)

Gunakan matriks ini saat memilih pekerjaan, menguji build dan mencatat kemajuan. Ruang lingkupnya editor Linux `apps/wordcraft-lite`. Fitur aplikasi WordCraft lengkap, CLI, Excel dan PowerPoint tidak masuk hitungan. [Katalog WordCraft utama](target-app-parity.md) membahas produk yang berbeda.

**Kesimpulan awal untuk mode klasik.** Versi pengembangan setelah v0.2.0 mengedit gaya per pilihan dan perataan per paragraf serta mempertahankan format dasar DOCX sederhana. Jika struktur dokumen tak didukung, impor dapat beralih ke teks badan saja. Untuk surat berkop, tabel anggaran atau dokumen yang harus dicetak sama persis, simpan sumber asli dan gunakan editor yang mempertahankan tata letak.

## Cara membaca

- **Ada** berarti tindakan dasar dapat dilakukan lewat GUI Lite. **Terbatas** berarti hanya sebagian alur yang tersedia. **Belum** berarti alur acuan tidak dapat diselesaikan. Tombol yang mirip bukan bukti kesetaraan.
- **P1** menunjang penyusunan, penyimpanan dan pencetakan surat serta laporan. **P2** menunjang dokumen panjang dan pekerjaan berulang. **P3** dievaluasi setelah kebutuhan utama dan batas memori terpenuhi. Prioritas ini usulan untuk proyek Lite.
- Setiap baris mewakili satu kemampuan atau kelompok perintah terkait. Ini sampel acuan, bukan inventaris semua perintah Word. Kelompok didasarkan pada pekerjaan pengguna sehingga letaknya bisa berbeda dari menu historis. Total tidak boleh diartikan sebagai persentase kesiapan atau penghematan RAM.
- Status berasal dari peninjauan [editor](../apps/wordcraft-lite/src/main.rs), [kontrol klasik](../apps/wordcraft-lite/src/classic.rs) dan [skrip uji](../ports/armv6/gui-smoke.sh). Kolom uji menjelaskan cara memeriksa kemampuan, termasuk tes yang belum dilakukan. Dukungan pada Pi fisik dicatat terpisah.

## Ringkasan

Versi v0.6.0 menambahkan FORMAT-06 dan FORMAT-07 setelah EDIT-06 dan EDIT-07 pada v0.5.0. [Panduan penggunaan](../ports/armv6/GUI.md) menjelaskan batas pencarian dan penggantian. [Tinjauan format seleksi](REVIEW-ARMv6-2026-12-19-selection.md) mencatat pengujian dan keterbatasan.

| Menu | Kelompok | Ada | Terbatas | Belum | P1 |
|---|---:|---:|---:|---:|---:|
| File | 15 | 13 | 2 | 0 | 10 |
| Edit | 9 | 8 | 1 | 0 | 7 |
| View | 11 | 11 | 0 | 0 | 8 |
| Insert | 13 | 11 | 2 | 0 | 5 |
| Format | 13 | 13 | 0 | 0 | 8 |
| Tools | 8 | 4 | 2 | 2 | 0 |
| Table | 10 | 9 | 1 | 0 | 7 |
| Window | 3 | 1 | 0 | 2 | 0 |
| Help | 2 | 1 | 1 | 0 | 0 |
| **Total** | 84 | 71 | 9 | 4 | 45 |

## File

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| FILE-01 | Dokumen kosong | Ada | P1 | Ctrl+N membuka dokumen kosong di samping dokumen lain. |
| FILE-02 | Dokumen dari templat DOT | Ada | P3 | File → New → From Existing Document membuka salinan tanpa nama dari DOTX, DOT, OTT atau dokumen biasa. Templat tidak tertimpa. |
| FILE-03 | Buka DOC 97–2002 | Ada | P2 | Dibuka saja, lalu disimpan sebagai DOCX, ODT atau RTF. Bandingkan surat biner DOC berisi tabel dan kop. |
| FILE-04 | Buka teks biasa | Ada | P1 | TXT dibuka lewat dialog Open. Uji CRLF dan karakter beraksen. |
| FILE-05 | Buka RTF | Ada | P2 | Dibaca dan disimpan oleh mesin WordCraft. Periksa gaya, tab dan paragraf. Header dan footer belum ikut disimpan. |
| FILE-06 | Simpan ke berkas aktif | Ada | P1 | Ctrl+S menulis ke berkas aktif. Uji pemulihan jika ruang habis. |
| FILE-07 | Simpan dengan nama lain | Ada | P1 | F12 membuka Save As. Nama tanpa jenis menjadi DOCX. Penimpaan selalu ditanyakan. |
| FILE-08 | Daftar dokumen terakhir | Ada | P3 | Empat berkas di menu File. Berkas yang sudah dipindah diberitahukan dan dikeluarkan dari daftar. |
| FILE-09 | Properti dokumen | Ada | P3 | File → Properties. Ubah judul dan subjek, lalu buka kembali. |
| FILE-10 | Ukuran dan orientasi kertas | Ada | P1 | File → Page Setup: A4, F4 215 × 330 mm, Letter, Legal, A5 dan A3, tegak atau mendatar. |
| FILE-11 | Margin cetak | Ada | P1 | File → Page Setup mengatur keempat margin dan gutter. Ukur hasil cetak. |
| FILE-12 | Pratinjau cetak | Terbatas | P1 | Halaman di layar memakai tata letak yang sama dengan PDF. Belum ada tampilan beberapa halaman sekaligus. |
| FILE-13 | Cetak | Terbatas | P1 | File → Print mengirim PDF ke lp. Memerlukan cups-client. Belum diuji dengan printer. |
| FILE-14 | Keluar dengan perlindungan draf | Ada | P1 | Save, Don't Save atau Cancel untuk setiap dokumen yang berubah. |
| FILE-15 | Pemulihan setelah mati mendadak | Ada | P1 | Salinan paling sering sekali semenit. Matikan paksa program, buka lagi, lalu pilih Open. |

## Edit

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| EDIT-01 | Mengetik dan menghapus | Ada | P1 | Ketik, tekan Enter, hapus karakter dan gabungkan paragraf. |
| EDIT-02 | Pilih sebagian teks | Ada | P1 | Seret tetikus dan uji Shift dengan tombol arah. |
| EDIT-03 | Pilih semua | Ada | P1 | Pilih seluruh isi dengan Ctrl+A. |
| EDIT-04 | Potong, salin dan tempel | Ada | P1 | Format dan tabel ikut di dalam WordCraft. Teks polos dari dan ke aplikasi X11 lain. |
| EDIT-05 | Urungkan dan ulangi | Ada | P1 | Uji Ctrl+Z dan Ctrl+Y pada teks dan format pilihan. Riwayat dibatasi sesuai ukuran draf. |
| EDIT-06 | Cari | Ada | P1 | Ctrl+F, F3, kembali ke awal dan Match case. Frasa literal dalam satu baris. |
| EDIT-07 | Ganti dan ganti semua | Ada | P1 | Ctrl+H, Alt+R atau Alt+A. Uji gaya campuran dan batalkan seluruh penggantian dengan Ctrl+Z. |
| EDIT-08 | Lompat ke halaman | Ada | P2 | F5 lalu nomor halaman. |
| EDIT-09 | Tempel khusus | Terbatas | P3 | Ctrl+Shift+V menempel teks tanpa gaya. |

## View

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| VIEW-01 | Bilah menu klasik | Ada | P1 | Kesembilan menu, isinya dan submenunya mengikuti urutan acuan, dan hanya memuat perintah yang bekerja. |
| VIEW-02 | Toolbar standar | Ada | P1 | Dua puluh ikon berisi berkas, cetak, ejaan, papan klip, urungkan, sisipan, cari dan zoom. |
| VIEW-03 | Toolbar pemformatan | Ada | P1 | Gaya, huruf, ukuran, B/I/U, perataan, daftar, inden, sorotan dan warna. Tombol mengikuti posisi kursor. |
| VIEW-04 | Penggaris horizontal | Ada | P1 | Skala sentimeter kertas. Seret penanda inden atau tab. Klik untuk memasang tab, klik penandanya untuk mengubah jenisnya. |
| VIEW-05 | Penggaris vertikal | Ada | P3 | Seret batas margin atas atau bawah. Tampil di Page Layout saja. |
| VIEW-06 | Tampilan penyuntingan biasa | Ada | P1 | View → Draft dan View → Page Layout. |
| VIEW-07 | Tampilan cetak per halaman | Ada | P1 | Halaman, kop, kaki, catatan kaki dan pemisah halaman tampil sesuai tata letak PDF. |
| VIEW-08 | Perbesaran tampilan | Ada | P1 | 25–400%, Fit Page Width dan Ctrl+roda tetikus. |
| VIEW-09 | Bilah status | Ada | P1 | Halaman, bagian, posisi, baris, kolom, TRK dan OVR. |
| VIEW-10 | Panel tugas | Ada | P3 | Ctrl+F1: dokumen baru, gaya dan format, serta papan klip. Tutup kembali tanpa mengubah isi. |
| VIEW-11 | Peta dokumen dan kerangka | Ada | P2 | View → Outline, dan View → Document Map untuk melompat lewat judul. |

## Insert

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| INSERT-01 | Simbol | Ada | P2 | Insert → Symbol berisi 60-an simbol. |
| INSERT-02 | Pemisah halaman | Ada | P1 | Ctrl+Enter. |
| INSERT-03 | Pemisah bagian | Ada | P1 | Insert → Break: halaman berikutnya, halaman sama, genap atau ganjil. Ubah orientasi di bagian kedua saja. |
| INSERT-04 | Nomor halaman | Ada | P1 | Atas atau bawah, tiga perataan, dan Page X of Y. Insert → Page Number Format mengatur angka awal dan bentuk angka (1, i, I, a, A). |
| INSERT-05 | Header dan footer | Ada | P1 | Klik dua kali di atas atau di bawah badan halaman. Halaman pertama serta ganjil-genap berbeda di Page Setup. |
| INSERT-06 | Gambar dari berkas | Terbatas | P1 | PNG, JPG, GIF, BMP dan SVG. Tarik sudut untuk mengubah ukuran, tarik badannya untuk memindahkan. Belum dapat dipotong. |
| INSERT-07 | Kotak teks dan bentuk | Terbatas | P2 | Bilah gambar bentuk berisi 17 pilihan. Bentuk dapat digambar, ditarik, diputar dan diwarnai. Shift+klik lalu Group mengelompokkannya. |
| INSERT-08 | Tautan dan penanda | Ada | P2 | Insert → Hyperlink dan Bookmark. |
| INSERT-09 | Tanggal, waktu dan field | Ada | P2 | Insert → Date and Time, tetap atau diperbarui sendiri. |
| INSERT-10 | Catatan kaki dan akhir | Ada | P2 | Insert → Reference → Footnote dan Endnote. |
| INSERT-11 | Daftar isi otomatis | Ada | P2 | Insert → Reference → Table of Contents. F9 memperbarui. |
| INSERT-12 | Keterangan dan rujukan silang | Ada | P2 | Keterangan bernomor, rujukan silang ke judul, keterangan dan penanda, serta daftar gambar. F9 memperbarui. |
| INSERT-13 | Persamaan | Ada | P2 | Insert → Equation dengan galeri struktur, simbol dan 14 rumus. Buka ulang DOCX lalu sunting pecahannya. Bagian rumus belum dapat dipilih. |

## Format

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| FORMAT-01 | Jenis dan ukuran huruf | Ada | P1 | Semua huruf yang terpasang. Times New Roman, Arial dan Courier New memakai pengganti berukuran sama. |
| FORMAT-02 | Tebal, miring, garis bawah | Ada | P1 | Terapkan Ctrl+B, Ctrl+I dan Ctrl+U ke kata berbeda lalu buka kembali DOCX. |
| FORMAT-03 | Warna teks dan sorotan | Ada | P2 | Palet berpetak: 40 warna huruf dan warna lain, serta 15 warna sorotan. |
| FORMAT-04 | Superskrip dan subskrip | Ada | P2 | Format → Font. |
| FORMAT-05 | Perataan paragraf | Ada | P1 | Kiri, tengah, kanan dan rata kiri-kanan. |
| FORMAT-06 | Inden baris pertama dan gantung | Ada | P1 | Ctrl+Shift+P membuka Paragraph. Uji inden kiri, kanan, baris pertama dan gantung pada paragraf panjang serta setelah buka ulang DOCX. |
| FORMAT-07 | Spasi baris dan paragraf | Ada | P1 | Spasi tunggal, 1,5 dan ganda serta Before dan After dalam poin. Uji Undo dan penyimpanan ulang DOCX. |
| FORMAT-08 | Tab dan titik pemandu | Ada | P1 | Format → Tabs atau penggaris: kiri, tengah, kanan, desimal dan batang dengan garis pengisi, serta jarak bawaan. Tersimpan di DOCX. ODT tidak menyimpan tab batang. RTF menyimpannya mulai v0.20.1. |
| FORMAT-09 | Daftar butir dan penomoran | Ada | P1 | Enter meneruskan nomor, Tab mengubah tingkat. Format → Bullets and Numbering memilih gaya butir atau nomor, tingkat, dan angka awal. |
| FORMAT-10 | Gaya paragraf dan karakter | Ada | P1 | Gaya dapat diterapkan, dibuat dari teks, diubah lewat dialog, disamakan dengan teks dan dihapus. Dialog memuat sifat yang umum, belum tab dan garis. |
| FORMAT-11 | Kolom teks | Ada | P2 | Format → Columns dengan jarak dan garis pemisah. |
| FORMAT-12 | Garis tepi dan arsiran | Ada | P2 | Format → Borders and Shading untuk paragraf. |
| FORMAT-13 | Salin format | Ada | P2 | Ikon kuas atau Ctrl+Shift+C. |

## Tools

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| TOOLS-01 | Hitung kata | Ada | P2 | Tools → Word Count, termasuk seleksi. |
| TOOLS-02 | Pemeriksaan ejaan | Terbatas | P2 | Inggris, dan Indonesia bila paket `hunspell-id` terpasang (Tools → Language). Berjalan saat diminta, bukan sambil mengetik. |
| TOOLS-03 | Koreksi otomatis | Ada | P2 | Tools → AutoCorrect. Daftar ejaan bahasa Inggris mati di luar lokal Inggris. |
| TOOLS-04 | Surat massal | Ada | P2 | Panel surat massal: penerima dari CSV atau lembar kerja, kolom, blok alamat, baris salam, pratinjau, gabung ke dokumen baru. |
| TOOLS-05 | Amplop dan label | Ada | P3 | Dibuat sebagai dokumen baru; sembilan lembar label A4 dan Letter. |
| TOOLS-06 | Komentar dan pelacakan perubahan | Terbatas | P2 | Lacak, terima dan tolak perubahan, satu per satu atau semua. View → Markup menyembunyikan tandanya. Komentar dibaca, dibalas, diubah, dihapus dan ditandai selesai di panel tugas. Belum ada balon komentar di halaman. |
| TOOLS-07 | Bandingkan dokumen | Belum | P3 | Buka dua versi, periksa beda dan pertahankan sumber. |
| TOOLS-08 | Makro | Belum | P3 | Evaluasi kebutuhan otomasi secara terpisah. Jangan mengeksekusi makro dari dokumen uji. |

## Table

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| TABLE-01 | Buat tabel dengan sel | Ada | P1 | Table → Insert → Table. Tab pindah sel. |
| TABLE-02 | Tambah dan hapus baris atau kolom | Ada | P1 | Menu Table. |
| TABLE-03 | Gabung dan pecah sel | Ada | P1 | Merge Cells dan Split Cells. |
| TABLE-04 | Lebar kolom dan tinggi baris | Ada | P1 | Seret garis tabel atau lewat Table Properties. Klik ganda garis kolom memaskan lebarnya. |
| TABLE-05 | Garis dan warna sel | Terbatas | P1 | Lewat Borders and Shading pada sel yang dipilih. |
| TABLE-06 | Kepala tabel berulang | Ada | P1 | Heading Row Repeats. |
| TABLE-07 | Baris lintas halaman | Ada | P1 | Table Properties → Row may break. |
| TABLE-08 | Urutkan dan hitung | Ada | P2 | Table → Sort menurut kolom pertama. Table → Formula, misalnya =SUM(ABOVE). |
| TABLE-09 | Konversi teks dan tabel | Ada | P2 | Table → Convert mengubah teks bertab menjadi sel dan sebaliknya. |
| TABLE-10 | Gaya tabel dan perataan sel | Ada | P2 | Table → Table Style dan Cell Alignment. |

## Window

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| WINDOW-01 | Beberapa dokumen | Ada | P2 | Menu Window berisi dokumen yang terbuka. |
| WINDOW-02 | Jendela kedua untuk dokumen yang sama | Belum | P3 | Pastikan kedua tampilan mengikuti perubahan yang sama. |
| WINDOW-03 | Bagi tampilan | Belum | P3 | Tampilkan awal dan akhir dokumen secara bersamaan. |

## Help

| ID | Kemampuan pembanding | Status | Prioritas | Uji penerimaan dan batas saat ini |
|---|---|---|---|---|
| HELP-01 | Bantuan penggunaan | Terbatas | P2 | Buka petunjuk singkat pintasan dan batas impor. Belum dapat mencari topik. |
| HELP-02 | Informasi versi | Ada | P3 | Help → About. |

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
