# WordCraft Lite dengan tampilan klasik

Sejak v0.10.0 aplikasi terbuka dalam **mode halaman**: jendela bergaya pengolah kata akhir 1990-an di atas mesin dokumen WordCraft yang sama dengan versi desktop. Mulai v0.11.0 nama yang tampil di jendela adalah **Ruztpi WordCraft**.

| Mode | Perintah | Kegunaan |
|---|---|---|
| Halaman | `./wordcraft-lite [berkas...]` | Bawaan. Halaman sesuai cetakan, tabel, kop, daftar, PDF. X11 langsung, tanpa OpenGL. |
| Draf | `./wordcraft-lite --direct` | Paling ringan. Teks dengan tebal dan garis bawah. |
| Klasik | `./wordcraft-lite --classic` | Antarmuka eframe lama. Memerlukan OpenGL. |

[Tinjauan v0.2.0](../../docs/REVIEW-ARMv6-2026-12-19.md) · [Pembaruan pemformatan](../../docs/REVIEW-ARMv6-2026-12-19-selection.md)

## Mencoba editor

Untuk Raspberry Pi 1 atau Zero generasi pertama, pilih paket [GitHub Releases](https://github.com/isutriadi/wordcraft-lite/releases) sesuai pemuat sistem. Periksa dengan `uname -m`, `cat /etc/os-release` dan `ls -l /lib/ld*`. Keduanya memakai ARMv6 hard-float 32-bit.

| Sistem | Pemuat | ZIP |
|---|---|---|
| Alpine Linux armhf | `/lib/ld-musl-armhf.so.1` | `wordcraft-lite-armv6-musleabihf.zip` |
| Raspberry Pi OS 32-bit glibc | `/lib/ld-linux-armhf.so.3` | `wordcraft-lite-armv6-gnueabihf.zip` |

Kedua ZIP berisi executable bernama sama. Ekstrak paket yang sesuai di folder baru. Di terminal desktop X11, jalankan perintah berikut.

```sh
chmod +x wordcraft-lite
./wordcraft-lite --check-runtime
./wordcraft-lite
```

Sejak v0.6.1, `--check-runtime` mencetak target ARM dan pustaka C lalu keluar sebelum membuka jendela. Di Alpine, cari `arm / musl`. Jika shell melaporkan `not found` walau berkas ada dan memiliki izin eksekusi, periksa kembali pemuat dan ZIP. Jangan mengganti pemuat dengan symlink. Paket GNU v0.6.0 tidak ditujukan untuk Alpine musl.

## Mode halaman mulai v0.10.0

Pasang font bermetrik sama dengan Times New Roman, Arial dan Courier New. Di Alpine: `apk add font-liberation`. Tanpa font itu huruf bawaan dipakai dan panjang baris dapat berbeda. Mode ini memerlukan sesi X11 TrueColor 16-bit atau 24-bit, tanpa Mesa.

- **Berkas.** Membuka dan menyimpan DOCX, ODT, RTF, TXT, Markdown dan HTML. DOC hanya dibuka: mulai v0.16.2 Ctrl+S pada berkas DOC menawarkan nama DOCX. Ctrl+S menulis ke berkas yang sama, F12 memilih nama baru. Bagian dokumen yang tidak dapat diedit di jendela ini tetap disimpan oleh mesin dokumen. TXT dan Markdown hanya menyimpan teks. File → Export PDF membuat PDF. File → Print memerlukan program `lp` dari `cups-client`.
- **Pemulihan.** Mulai v0.18.0 dokumen yang belum disimpan disalin ke `~/.local/state/ruztpi-wordcraft/recovery`, paling sering sekali semenit dan sebisanya saat Anda berhenti mengetik. Setelah listrik padam atau program terhenti, WordCraft menawarkan salinan itu saat dibuka lagi. Berkas → Recover Documents menampilkannya kembali. Salinan dihapus setelah dokumen disimpan atau ditutup. Dokumen berkata sandi tidak disalin. Ketikan sekitar satu menit terakhir dapat hilang.
- **Berkas terakhir.** Mulai v0.18.0 empat dokumen yang terakhir dibuka atau disimpan ada di bagian bawah menu Berkas. Tekan Alt+B lalu 1 sampai 4.
- **Dialog berkas.** Mulai v0.11.0 Open, Save As, Insert dan Export PDF memakai dialog bersama aplikasi Ruztpi ([ruztpi-dialog](https://github.com/dev-sutriadi/oldraspi-common)). Teksnya memerlukan font DejaVu Sans (`apk add font-dejavu`). Mulai v0.16.1 nama berkas dapat disunting dengan klik, panah, Home, End, Delete, seleksi, salin-tempel dan Ctrl+Z.
- **Bahasa.** Mulai v0.12.0 menu, dialog dan pesan mode halaman berbahasa Indonesia, atau Inggris bila `LC_ALL`, `LC_MESSAGES` atau `LANG` diawali `en`. Istilah umum berasal dari `ruztpi-text`, sisanya dari [`lang/id.txt`](../../apps/wordcraft-lite/lang/id.txt). Pesan galat dari mesin dokumen, nama gaya, mode `--direct` dan `--classic` tetap berbahasa Inggris.
- **Tampilan.** Mulai v0.17.0 menu, bilah alat dan dialog bergaya Office XP: datar, dengan sorotan biru muda dan ikon di samping perintah. Isi kesembilan menu mengikuti susunan Word XP, dengan submenu, dan hanya memuat perintah yang bekerja. Tampilan → Bilah alat menyembunyikan bilah Standar, Format atau Gambar bentuk, untuk layar kecil. Dialog berkas dan warna memakai tampilan bersama Ruztpi.
- **Keyboard.** F10 atau Alt+huruf membuka menu, F6 memilih bilah alat lalu panel tugas, Shift+F10 membuka menu konteks. Panah kanan atau Enter membuka submenu, panah kiri atau Esc menutupnya. Help → Keyboard Shortcuts memuat pintasan lain. Di dalam dialog gunakan Tab, panah, Spasi, Enter dan Esc.
- **Halaman.** Kertas bawaan mengikuti lokal, atau A4 jika lokal kosong. File → Page Setup menyediakan A4, F4 215 × 330 mm, Letter, Legal, A5 dan A3. Klik dua kali di atas atau di bawah badan halaman untuk mengedit kop dan kaki.
- **Gambar dan bentuk.** Mulai v0.13.0 klik gambar, bentuk atau tepi kotak teks untuk memilihnya. Tarik kotak kecil di tepinya untuk mengubah ukuran dan tarik badannya untuk memindahkan. Sudut gambar menjaga proporsi, dan untuk bentuk tahan Shift. Gambar yang sebaris dengan teks berpindah di dalam teks. Pilih letak lain lewat Format → Object atau klik dua kali. Panah menggeser objek yang mengambang 6 poin, dengan Ctrl 1 poin.
- **Bilah gambar bentuk.** Bilah di bawah halaman berisi garis, panah, persegi, elips, kotak teks dan dua belas bentuk lain, serta warna isi, warna garis, tebal garis dan putar. Pilih alat lalu seret di halaman. Tanpa tetikus, F6 lalu panah memilih alat dan Enter memasang ukuran baku. View → Toolbars → Drawing menyembunyikan bilah ini.
- **Warna.** Mulai v0.15.0 warna font, sorotan, isi dan garis bentuk dipilih dari palet berpetak dengan nama warnanya. Warna lain... membuka bidang warna dan isian kode `#rrggbb`, kecuali untuk sorotan karena DOCX hanya mengenal 15 warna. Panah, Enter dan Esc berlaku di palet. Palet dan dialognya berasal dari `ruztpi-dialog`.
- **Persamaan.** Mulai v0.16.0 Insert → Equation atau Alt+= membuat rumus langsung di halaman, dan bilah Equation menggantikan Drawing selama rumus disunting. Ketik `1/2`, `x^2` atau `\sqrt` lalu spasi, atau pilih struktur, simbol dan rumus siap pakai dari galeri di bilah itu. Tab pindah ke tempat kosong berikutnya, panah bergerak di dalam rumus dan Esc keluar. Klik rumus untuk menyuntingnya lagi. Klik kanan membuka menu baris dan kolom matriks, batas integral, nomor persamaan dan bentuk sebaris. Di DOCX rumus disimpan sebagai persamaan Word (OMML). Huruf matematika berasal dari `font-dejavu`.
- **Penggaris.** Seret segitiga atas untuk baris pertama dan segitiga bawah untuk inden kiri atau kanan. Klik di antara keduanya untuk memasang tab. Mulai v0.19.0 kotak di ujung kiri penggaris memilih jenis tab berikutnya: kiri, tengah, kanan, desimal atau batang (klik kanan untuk mundur). Klik penanda tab untuk mengubah jenis atau garis pengisinya (mulai v0.22.0 ditampilkan sebagai contoh karakternya; DOCX hanya menyimpan empat pengisi itu, jadi karakter lain belum bisa), seret untuk memindahkannya, tarik keluar dari penggaris untuk menghapusnya, atau klik ganda untuk membuka Format → Tabs. Dialog itu memuat daftar tab paragraf dan jarak tab bawaan, dan juga terbuka dari tombol Tabs... di dialog Paragraph.
- **Penggaris kiri.** Mulai v0.20.0 tampilan halaman punya penggaris vertikal. Seret batas abu-abu dan putih untuk mengubah margin atas atau bawah, atau klik ganda untuk membuka Page Setup. View → Ruler menampilkan atau menyembunyikan kedua penggaris.
- **Panel tugas.** Mulai v0.21.0 View → Task Pane atau Ctrl+F1 membuka panel di kanan halaman. Klik judulnya untuk berganti antara Dokumen baru, Gaya dan format, dan Papan klip. Panel tertutup saat WordCraft dibuka, agar halaman mendapat ruang.
- **Komentar.** Mulai v0.23.0 panel tugas punya halaman Komentar (View → Comments). Insert → Comment atau Ctrl+Alt+M membuat komentar dan membuka panel. Klik komentar untuk melompat ke teksnya; klik kanan atau Shift+F10 untuk membalas, mengubah, menandai selesai atau menghapus.
- **Gambar.** Mulai v0.24.0 klik kanan gambar atau bentuk untuk memotong gambar (Crop), menaruhnya di depan atau di belakang teks, dan mengelompokkan. Shift+klik memilih lebih dari satu objek sebelum Group. Urutan antar objek belum dapat diatur.
- **Latar halaman.** Mulai v0.24.0 Format → Background memberi tanda air teks, warna halaman, dan bingkai halaman.
- **Kata sandi.** Mulai v0.24.0 File → Password menyimpan DOCX dan ODT terenkripsi; membukanya meminta kata sandi. Format lain ditolak selama kata sandi terpasang. Kata sandi yang lupa tidak dapat dipulihkan.
- **Surat massal.** Mulai v0.24.0 Tools → Letters and Mailings membuka panel surat massal: pilih penerima dari CSV atau lembar kerja, sisipkan kolomnya, lihat pratinjau per data, lalu gabungkan ke dokumen baru. Amplop dan label dibuat sebagai dokumen baru. Daftar penerima tidak ikut tersimpan di dokumen, jadi dipilih lagi setelah dokumen dibuka ulang.
- **Keterangan dan rujukan.** Mulai v0.24.0 Insert → Reference punya Caption, Cross-reference dan Table of Figures. F9 memperbarui nomor dan rujukan.
- **Gaya tabel.** Mulai v0.24.0 Table → Table Style memilih gaya dan bagian yang ditonjolkan (baris judul, baris berselang, kolom pertama, baris total), dan Table → Cell Alignment memberi sembilan perataan sel.
- **Nomor halaman dan daftar.** Mulai v0.23.0 Insert → Page Number Format mengatur bentuk angka dan angka awal, dan Format → Bullets and Numbering memilih gaya butir atau nomor, tingkat, dan angka awal daftar.
  - *Dokumen baru* juga terbuka dari File → New: dokumen kosong, dokumen baru dari isi berkas lain (termasuk templat DOTX, DOT dan OTT) dan berkas terakhir. Ctrl+N langsung membuat dokumen kosong.
  - *Gaya dan format* juga terbuka dari Format → Styles and Formatting. Klik gaya untuk menerapkannya. Klik kanan atau panah di ujung gaya untuk menyamakan gaya dengan teks di kursor atau menghapus gaya buatan sendiri. New Style membuat gaya dari format teks di kursor. ¶ menandai gaya paragraf dan a gaya karakter.
  - *Papan klip* juga terbuka dari Edit → Clipboard. Isinya sampai 24 teks, tabel atau objek yang disalin di WordCraft sejak dibuka, paling banyak 24 MiB. Klik untuk menempel. Salinan dari aplikasi lain tidak masuk daftar.
  - Tanpa tetikus: F6 dua kali masuk ke panel, panah atas dan bawah memilih, panah kiri dan kanan berganti panel, Enter menjalankan, Shift+F10 membuka menu dan Esc kembali ke teks.
- **Zoom.** Lebar halaman menyesuaikan jendela sampai 100%. Ctrl+roda atau kotak zoom memilih 25–400%.
- **Papan klip.** Salin-tempel di dalam WordCraft membawa format dan tabel. Aplikasi X11 lain menerima dan memberi teks polos, paling banyak 1 MiB sekali tempel.

Batas saat ini:

- **Tabel dan teks dengan tetikus.** Mulai v0.26.0 garis tabel dapat diseret untuk mengubah lebar kolom dan tinggi baris. Shift menggeser kolom di kanannya, bukan mengubah lebarnya. Klik ganda garis kolom memaskan lebarnya ke isi. Teks terpilih dapat diseret ke tempat lain, dan Ctrl menyalinnya. Klik kanan di dalam tabel membuka menu baris, kolom, gabung sel dan gaya. Tabel → Gaya tabel menampilkan contoh setiap gaya.
- **Gaya dan peta dokumen.** Mulai v0.27.0 Format → Modify Style, atau klik kanan gaya di panel tugas lalu Modify, mengubah huruf, perataan, spasi, inden baris pertama dan gaya berikutnya. View → Document Map menampilkan judul bergaya Heading. Klik judul untuk melompat ke sana.
- **Kutipan, daftar pustaka dan indeks.** Mulai v0.27.0 Insert → Reference punya Citation, Bibliography, Citation Style, Mark Index Entry, Index dan Update Lists. Pilih sumber lama di dialog Citation untuk mengutipnya lagi atau mengubahnya. F9 tidak memperbarui daftar; pakai Update Lists.
- **Arab dan tulisan kanan-ke-kiri.** Mulai v0.28.0 huruf mengikuti tata letak keyboard yang aktif (misalnya `setxkbmap -layout us,ara`). Saat beralih ke Arab atau Ibrani, paragraf yang masih kosong menjadi kanan-ke-kiri, dan kembali saat beralih ke Latin. Arah juga bisa dipilih di Format → Text Direction. Mode draf (`--direct`) belum mendukungnya.
- **Teks otomatis dan penerima surat massal.** Mulai v0.29.0 Insert → AutoText (Alt+F3) menyimpan seleksi dengan nama dan menyisipkannya di dokumen mana pun; ketik namanya lalu F3 untuk menggantinya langsung. Disimpan di `~/.local/state/ruztpi-wordcraft/autotext.docx`. Panel surat massal punya Sort and Filter: satu urutan dan satu syarat saring.
- Pemeriksaan ejaan berjalan saat diminta (F7). Kamus Inggris sudah ada di dalam aplikasi. Mulai v0.25.0 bahasa Indonesia memakai kamus Hunspell `id_ID` dari sistem (`/usr/share/hunspell`, paket `hunspell-id`). Kamus itu berlisensi LGPL-3 dan dipasang terpisah, tidak disertakan dalam biner. Di desktop berbahasa Indonesia, dokumen baru langsung ditandai bahasa Indonesia. Bahasa teks dipilih lewat Alat → Bahasa. Di uji x86, memuat kamus Indonesia menambah sekitar 5 MB memori.
- Komentar belum tampil sebagai balon di halaman; isinya dibaca di panel tugas. Dialog ubah komentar hanya untuk komentar satu paragraf.
- Memutar objek memakai tombol putar 90 derajat atau isian derajat di Format → Object, belum dengan menarik.
- Memotong gambar, mengelompokkan objek dan teks di dalam bentuk selain kotak teks belum tersedia di jendela.
- Bagian rumus belum dapat dipilih dengan menyeret, dan petunjuk di dalam rumus kosong ("Type an equation") masih berbahasa Inggris.
- Panel gaya belum memiliki dialog untuk mengubah setiap sifat gaya. Format dulu teksnya, lalu samakan gayanya.
- Belum ada simpan otomatis, dukungan pembaca layar, IME atau komposisi tombol mati.
- Pengaturan seperti zoom dan AutoCorrect kembali ke bawaan setiap kali aplikasi dibuka.

Uji [page-window.sh](page-window.sh) mengetik, memformat, membuat tabel dan persamaan, menggambar dan menarik bentuk, menyimpan, membuka ulang dan mengekspor PDF tanpa GLX, lalu memastikan proses tidak memakai CPU saat diam dan teks yang belum disimpan kembali setelah proses dimatikan paksa.

## Mode draf X11 langsung

Jalankan `./wordcraft-lite --direct` pada desktop atau ARM. Judulnya **Ruztpi WordCraft - X11**. Cukup sesi X11 dengan visual TrueColor dan font server 9x15 atau fixed. Mode ini tidak memerlukan Mesa, OpenGL atau libxkbcommon-x11. Pastikan kursor berada di jendela editor.

- Langsung ketik. Gunakan panah, Home, End, Page Up/Down, Ctrl+Home/End, Shift+panah, klik atau seret untuk seleksi. Roda tetikus menggulir. Tab menyisipkan empat spasi.
- Ctrl+A memilih semua. Ctrl+C/X/V memakai papan klip internal editor. Ctrl+Z/Y mengurungkan atau mengulangi perubahan dalam riwayat terbatas. Ctrl+F mencari teks persis.
- Ctrl+S menyimpan salinan baru. Ketik nama seperti `uji.txt` atau `surat.docx` di bawah lalu Enter. Ctrl+O membuka berkas dengan cara serupa. Jalur relatif mengikuti folder kerja. Esc membatalkan. Ctrl+N memulai draf baru. Ctrl+Q keluar. Jika ada perubahan, Y membuang draf dan Esc kembali.
- Batas draf 65.536 karakter. **DOCX sederhana mempertahankan tebal dan garis bawah** yang diterapkan langsung pada teks. Format lain, gambar, tabel dan tata letak tidak dipertahankan. Impor struktur kompleks dapat turun menjadi teks polos. Gunakan nama baru dan simpan sumber. Untuk format lebih lengkap, buka sumber dengan `--classic`.
- Pemetaan keyboard memakai grup X11 pertama tanpa IME atau komposisi. Tampilan font inti terbatas pada Latin-1. Karakter di luar jangkauan tampil sebagai tanda tanya, teks aslinya tetap disimpan. Belum ada dukungan pembaca layar pada mode ini.

### Tebal dan garis bawah mulai v0.9.0

1. Ketik **Ini adalah WordCraft Lite**. Pilih kata pertama dengan tetikus atau Shift+panah. Tekan **Ctrl+B** atau pilih **Format → Bold**. Tombol B tampak ditekan.
2. Pilih kata terakhir dan tekan **Ctrl+U** atau pilih **Format → Underline**. Format bisa digabung. Jika hanya sebagian seleksi sudah diberi format, perintah meratakan format itu ke seluruh seleksi. Ulangi untuk melepasnya.
3. Tanpa seleksi, B dan U mengatur ketikan berikutnya. Saat kursor berpindah, format mengikuti posisi baru. Ctrl+C/X/V di dalam editor membawa kedua format. Ctrl+Z/Y juga memulihkan perubahan format dan seleksi.
4. Tekan Ctrl+S, masukkan nama baru seperti `latihan.docx`, lalu Enter. Buka ulang dengan Ctrl+O dan periksa kedua kata. **TXT hanya memuat teks polos**. Bila membutuhkan format, simpan juga salinan DOCX sebelum menutup editor.

Mode ini menggambar tebal lewat satu sapuan tambahan bergeser satu piksel dan garis bawah lewat sebuah garis per rentang. Huruf tetap memakai lebar sel X11. Tebal dan garis bawah dalam DOCX disimpan sebagai properti teks.

### Menu dan ikon X11 mulai v0.8.0

- Klik **File**, **Edit**, **View**, **Format** atau **Tools**. F10 membuka menu. Gunakan panah kiri/kanan untuk berpindah menu, atas/bawah untuk memilih, Enter untuk menjalankan dan Esc untuk kembali mengetik.
- F6 memilih bilah alat. Gunakan panah untuk melihat nama perintah dan pintasan di bilah status. Urutan ikon dari kiri adalah New, Open, Save As, Cut, Copy, Paste, Undo, Redo, Bold, Underline, Find dan Word Count.
- **Tools → Word Count** atau Ctrl+G menghitung kata dan karakter seleksi. Jika tidak ada seleksi, perhitungan mencakup seluruh teks. Kata dipisahkan oleh spasi putih.
- **View → Ruler** atau Ctrl+R mengubah visibilitas penggaris kolom. **Smaller Text** dan **Larger Text** (Ctrl+minus dan Ctrl+plus atau Ctrl+=) memilih lebar sel font layar. Pilihan mengikuti font X11 yang tersedia (6x13, 8x13, 9x15, 10x20 atau fixed). Jika hanya satu tersedia, bilah status menjelaskannya. Tindakan ini tidak mengubah isi atau ukuran huruf dalam dokumen.
- X11 menggambar ikon asli 16 × 16 dari indeks palet 4 bit (128 bita per desain). Kode menggabungkan piksel sewarna per baris dan mengirim kelompok persegi panjang per warna. Redo memakai pencerminan Undo. Tidak ada berkas gambar untuk ikon. Palet RGB565 dipetakan ke visual TrueColor X11, tanpa mengubah konfigurasi kedalaman warna desktop.

## Mode klasik dengan pemformatan

Jalankan `./wordcraft-lite --classic` untuk memakai bilah format dan dialog di bawah.

Paket yang dipakai dalam uji Alpine meliputi `libgcc libx11 libxcursor libxi libxrandr libxkbcommon-x11 mesa-gl mesa-egl mesa-dri-gallium font-dejavu`. Jika ada yang belum terpasang, periksa ketersediaan dan ruang kosong sebelum menambahkannya melalui apk. Mode klasik memerlukan X11 dan OpenGL. Paket musl CLI versi lama tidak menyertakan editor grafis.

Jika jendela gagal terbuka, periksa DISPLAY, libX11, libXcursor, libXi, libXrandr, libxkbcommon-x11 dan driver Mesa. Untuk diagnosis, coba `LIBGL_ALWAYS_SOFTWARE=1 ./wordcraft-lite --classic`. Rendering software dapat meningkatkan pemakaian CPU dan RAM. Raspberry Pi OS Lite tanpa X11 belum dapat menampilkan jendela.

## Paragraph mulai v0.6.0

Tekan **Ctrl+Shift+P** atau pilih **Format → Paragraph**. Letakkan kursor di satu paragraf atau seleksi beberapa paragraf. Seleksi yang berakhir persis di awal paragraf berikutnya tidak mengubah paragraf itu. Jika nilainya beragam, dialog menampilkan nilai paragraf pertama dan hanya menerapkan pengaturan yang diedit.

- **Alignment** memilih rata kiri, tengah atau kanan.
- **Left** dan **Right** mengatur inden masing-masing tepi dalam poin (pt). Seret angka atau klik lalu ketik. Satu inci sama dengan 72 pt.
- **Special** menyediakan None, First line dan Hanging. Isi **By** untuk menentukan besarnya. First line menggeser baris pertama ke kanan. Hanging menggesernya ke kiri dari posisi baris lanjutan. Nilai Left minimal sebesar inden gantung agar baris pertama tetap di area teks.
- **Before** dan **After** mengatur spasi di atas dan di bawah paragraf. Di antara dua paragraf, editor memakai nilai terbesar dari After dan Before yang bersebelahan.
- **Line spacing** memilih Single, 1.5 lines atau Double. Di dalam dialog, gunakan Ctrl+1, Ctrl+5, Ctrl+2 atau Ctrl+T untuk inden gantung.
- **Preview** memperlihatkan skema perubahan. Pilih OK atau Ctrl+Enter untuk menerapkan, Cancel atau Esc untuk membatalkan. Ctrl+Z di draf mengurungkan semua perubahan dalam satu tindakan. Ctrl+Y mengulanginya. Paragraf baru mewarisi pengaturan saat Enter ditekan.

Simpan ke DOCX untuk mempertahankan format. TXT hanya memuat teks. Inden langsung dibatasi 144 pt dan jarak sebelum atau sesudah 72 pt. Impor kelipatan spasi dibatasi 1–3. Aturan Exactly, At least, inden berbasis karakter, gaya turunan dan spasi otomatis tidak direkonstruksi. Pada jendela sempit atau zoom tinggi, inden tampilan diperkecil agar teks tetap terbaca. Nilai yang disimpan tetap mengikuti dialog. Tampilan masih berupa draf, tanpa paginasi cetak.

## Find dan Replace mulai v0.5.0

- Buka **Edit → Find** atau tekan Ctrl+F. Jika ada seleksi satu baris, Lite menyalinnya ke kolom pencarian. Ketik kata atau frasa, lalu tekan Enter atau F3. Lite memilih hasil setelah kursor dan kembali ke awal jika sudah mencapai akhir. Tekan F3 untuk mengulang pencarian.
- Ctrl+H menampilkan **Replace**. Isi **Find what**, lalu klik **Replace with** atau tekan Alt+W. Aktifkan **Match case** jika kapitalisasi harus sama.
- **Replace** (Alt+R) hanya mengganti pilihan yang cocok. Bila pilihan belum cocok, perintah pertama memilih hasil berikutnya. Setelah penggantian, Lite mencari hasil berikutnya. **Replace All** (Alt+A) bekerja pada seluruh dokumen dari awal dan melewati hasil yang bertumpang tindih. Kosongkan pengganti untuk menghapus kecocokan.
- Esc menutup bilah dan mengembalikan fokus ke draf. Gunakan Ctrl+Z di draf untuk mengurungkan satu tindakan, termasuk seluruh Replace All. Ctrl+Y mengulanginya.
- Setiap karakter pengganti mewarisi gaya karakter pada posisi yang sama dalam hasil. Karakter tambahan mengikuti gaya karakter terakhir. Perataan paragraf tetap. Format salinan TXT hilang saat disimpan.
- Pencarian literal satu baris, hingga 1.024 karakter per kolom. Tanpa Match case, pencocokan memakai huruf kecil Unicode per karakter, tanpa normalisasi atau perluasan beberapa karakter. Tidak ada pola ekspresi reguler. Hasil di atas 65.536 karakter ditolak seluruhnya.

## Dialog Open dan Save As mulai v0.4.0

- Tekan Ctrl+O untuk membuka atau Ctrl+S untuk menyimpan salinan. Gunakan menu File atau ikon folder dan disket untuk perintah yang sama. Simpan perubahan sebelum membuka dokumen lain.
- Klik nama lalu Open atau klik dua kali. Dari kolom nama, gunakan panah atas atau bawah dan Enter. Alt+Up menuju induk, Home menuju folder pengguna, Refresh memuat ulang daftar. Ctrl+L di dalam dialog kembali ke kolom nama. Esc atau Cancel membatalkan. Folder terakhir diingat selama sesi.
- Pilih filter DOCX atau TXT. Both menampilkan keduanya. Save As melengkapi ekstensi yang belum ditulis sesuai pilihan. Nama yang sudah ada ditolak, termasuk ketika berkas muncul tepat sebelum penulisan. TXT hanya menyimpan teks.
- Daftar menampung maksimal 1.024 entri cocok pertama dalam urutan pembacaan direktori, lalu mengurutkannya dengan folder di depan. Lite hanya menggambar baris yang terlihat. Nama tersembunyi, tautan simbolis dan nama non-UTF-8 tidak muncul. Masukkan jalur lengkap berformat UTF-8 untuk berkas di luar daftar.
- Uji GUI mencakup simpan DOCX, penolakan penimpaan, buka dengan panah dan Enter, penyimpanan ulang, ekspor TXT dan pembatalan. Uji unit memeriksa filter, folder induk, nama Unicode dan batas daftar.

## Penyuntingan dan akses langsung

Panduan berikut berlaku untuk build yang memuat pemformatan per seleksi. Pada prarilis v0.2.0, format berlaku ke seluruh draf dan impor hanya mengambil teks.

- Ketik di lembar putih. Sebagai alternatif dialog, Ctrl+L di editor menampilkan dan memfokuskan kolom File. Gunakan jalur lengkap seperti `/home/pi/Documents/surat.docx`. Setelah mengisi jalur pilih **Open draft** atau tekan Ctrl+O. Periksa pemberitahuan hasil impor pada bilah status.
- Pilih rentang teks lalu atur font, ukuran, tebal (Ctrl+B), miring (Ctrl+I) atau garis bawah (Ctrl+U). Tanpa seleksi, perubahan huruf berlaku untuk teks selanjutnya. Klik di area draf untuk menggunakan pintasan. Untuk tampilan huruf yang sesuai, gunakan paket sistem `fonts-dejavu-core`. Bila font tidak tersedia, tampilan memakai huruf pengganti.
- Gunakan Left, Center (Ctrl+E) atau Right (Ctrl+R) untuk paragraf aktif. Saat menyeleksi beberapa paragraf, perataan berhenti di paragraf terakhir yang memuat karakter terpilih. Seleksi yang berakhir tepat di awal paragraf berikutnya tidak mengubah paragraf itu.
- Pilih persentase zoom di toolbar standar. Zoom hanya mengubah tampilan teks. Penggaris menunjukkan skala visual, bukan ukuran untuk mencetak. Menu View dapat menyembunyikan penggaris atau toolbar format.
- Untuk menyimpan langsung lewat kolom File, tekan Ctrl+L lalu masukkan jalur tujuan **baru**. Pilih **Save copy** atau tekan Ctrl+S. Folder harus sudah ada. DOCX menyimpan format per rentang dan perataan paragraf, TXT hanya teks. Jika penyimpanan gagal karena ruang habis, periksa kemungkinan keluaran parsial.
- Ctrl+N membuat draf kosong setelah perubahan disimpan. Ctrl+Z dan Ctrl+Y mengurungkan dan mengulangi perubahan teks serta format. Riwayat dibatasi hingga 32 keadaan dan anggaran data 2 MiB per arah, sehingga draf panjang menyimpan lebih sedikit langkah. Tools membuka hitungan kata. Table menyisipkan teks bertab tanpa membuat sel tabel.
- Lihat [matriks acuan Word 2002](../../docs/WORD-2002-CHECKLIST.md) untuk memeriksa fitur, prioritas dan keterbatasan.

## Batas dan pengujian

Gunakan dokumen uji tepercaya. Lite membaca format langsung pada paragraf teks sederhana, termasuk keluarga DejaVu yang tersedia, ukuran bulat 8–48 pt, tebal, miring, garis bawah sederhana dan perataan kiri, tengah atau kanan. Gaya turunan, tema dan font lain dapat berubah. Bila struktur badan memuat tabel, objek atau teks yang tidak dapat dipetakan ke paragraf asal, Lite memakai teks badan saja. Gambar, tata letak, tabel, header dan footer tidak dipertahankan dalam salinan. Pertahankan berkas asli. Tidak tersedia pencetakan atau pratinjau tata letak. Batas draf 65.536 karakter, masukan TXT 256 KiB, paket DOCX 2 MiB. Batas berkas terkompresi tidak membatasi pemakaian memori saat didekompresi.

Lite memakai workspace Cargo dan Cargo.lock sendiri di `apps/wordcraft-lite` agar fitur renderer Glow tidak ikut masuk ke aplikasi WordCraft utama. Dari akar repo, bangun di PC Linux dengan `CARGO_TARGET_DIR=target cargo build --locked --manifest-path apps/wordcraft-lite/Cargo.toml`. Jalankan `cargo test` dengan argumen yang sama untuk memeriksa konversi dan perlindungan data. Versi egui dan craft-libs di `apps/wordcraft-lite/Cargo.toml` harus sama dengan yang dipakai di Cargo.toml akar. Jalur ARM memakai skrip gui-build.sh di image cross-rs sesuai workflow. Uji GUI desktop memakai Xvfb, Mesa, xdotool dan ImageMagick. Bandingkan teks yang disimpan dengan teks yang diketik. Hasil di PC dan QEMU tidak menentukan apakah jendela dapat berjalan pada GPU Pi atau RAM 256 MB.

Ikuti [protokol uji perangkat](../../docs/PORTING-ARMv6.md) untuk mencatat memori sebelum membuka aplikasi, saat mengetik, setelah mengimpor DOCX dan saat menyimpan. Jangan menyimpulkan dukungan minimum 256 MB dari ukuran executable.
