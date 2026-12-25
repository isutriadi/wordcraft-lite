# Penerbitan WordCraft Lite

[Prarilis v0.3.0](https://github.com/isutriadi/wordcraft-lite/releases/tag/v0.3.0) memuat format per seleksi, perataan per paragraf dan penyimpanan ulang DOCX teks sederhana. Sumbernya [528f28f](https://github.com/isutriadi/wordcraft-lite/commit/528f28f1cd8f8eff32b3b18afa3b3582efb4a05c), dari [build 50456243580](https://github.com/isutriadi/wordcraft-lite/actions/runs/50456243580) melalui [workflow penerbitan](https://github.com/isutriadi/wordcraft-lite/actions/runs/50459472631).

## Setiap build fitur mendapat tag

Untuk setiap penambahan fitur Lite, awali judul commit dengan `feat(lite): ` atau `feat: `. Contohnya `feat(lite): tambahkan dialog Open`. Alternatifnya, tulis `[lite-feature]` dalam pesan commit. Saat squash, pertahankan penanda di pesan yang masuk ke cabang tujuan. Tidak perlu mengisi nomor versi. Mulai v0.16.1 perbaikan bug yang perlu dirilis memakai `fix(lite): ` dan menaikkan angka terakhir, misalnya v0.16.0 menjadi v0.16.1. Gunakan `fix:`, `docs:` atau `ci:` untuk perubahan yang tidak perlu dirilis.

1. [Classic GUI](../../.github/workflows/classic-gui.yml) berjalan untuk perubahan terkait Lite di `port/armv6-classic-gui` dan di `main` setelah workflow masuk ke sana. Pull request dan build manual tidak menerbitkan rilis otomatis.
2. Sesudah uji desktop, GUI X11, lint dan build serta uji ARMv6 berhasil, Classic GUI memanggil [Publish WordCraft Lite](../../.github/workflows/publish-lite.yml). Hanya tahap penerbitan yang memperoleh izin tulis.
3. [Pemilih tag](feature-tag.sh) mencari fitur sejak tag Lite terakhir yang menjadi leluhur commit. Harus ada perubahan selain Markdown pada `apps/wordcraft-lite`, `crates/doc` atau `crates/docx`. Judul `feat:` atau `feat(scope):` berlaku untuk commit yang menyentuh jalur itu. Penanda eksplisit berlaku juga untuk pesan merge. Satu build merangkum semua fitur yang belum dirilis, termasuk yang sebelumnya gagal diuji.
4. Nomor minor naik dari tag numerik `v0.X.Y` tertinggi di repositori. Sesudah v0.3.0, urutannya v0.4.0, v0.5.0 dan seterusnya. Tag menunjuk tepat ke SHA build. Bila sejak tag terakhir hanya ada `fix(lite): `, yang naik adalah angka terakhirnya. Pengulangan pada commit yang sudah diberi tag tidak menaikkan nomor. Versi ini terpisah dari `version.workspace` pada Cargo.toml akar. Mulai v0.10.0, `version` di `apps/wordcraft-lite/Cargo.toml` harus sama dengan tag berikutnya karena Help → About menampilkannya. Naikkan bersama Cargo.lock dalam pull request fitur atau perbaikan.
5. Workflow memeriksa identitas run, SHA-256 ZIP, tipe biner dan tangkapan layar. Mulai v0.6.1, prarilis publik menyimpan masing-masing satu ZIP dan biner ARMv6 untuk GNU serta Alpine musl, ZIP debug desktop Linux x86_64, PNG, ZIP dokumentasi dan `SHA256SUMS.txt`. Batasan GUI di Raspberry Pi fisik dan RAM 256 MB tetap dicantumkan sampai ada pengukuran perangkat.

Mulai v0.8.0 ZIP desktop memuat dua tangkapan layar hasil uji, `direct.png` untuk X11 langsung dan `classic.png` untuk mode klasik. Keduanya hanya dokumentasi. Uji [X11 langsung](direct-window.sh) berjalan dengan GLX dimatikan pada visual 16-bit (Alpine ARM1176) dan 24-bit (desktop), termasuk simpan lewat menu dan ikon.

Mulai v0.10.0 [uji mode halaman](page-window.sh) berjalan di desktop dan Alpine ARM1176 sebelum uji mode lain.

Mulai v0.9.0 uji X11 langsung juga memeriksa penempatan tebal dan garis bawah pada XML di DOCX pertama serta pada salinan yang dibuat setelah membuka ulang. Kedua uji dijalankan di desktop dan emulasi Alpine ARM1176.

## Pembersihan artefak mulai v0.4.0

Setelah publikasi, [skrip pembersihan](cleanup-released.sh) memeriksa target tag, kedelapan digest dan mengunduh ulang aset untuk memverifikasi SHA-256. Bila unduhan gagal atau isinya berbeda, pembersihan berhenti. Workflow hanya menghapus artefak Actions bernama `classic-desktop`, `wordcraft-lite-armv6-gnueabihf` dan `wordcraft-lite-armv6-musleabihf` milik Classic GUI pada commit yang sudah masuk ke riwayat rilis. ZIP dari run rilis harus identik dengan aset publik. Hasil percobaan terdahulu yang telah digantikan ikut dibersihkan, tanpa mengarsipkan setiap versi percobaan. Build lain yang masih berjalan, perubahan yang belum masuk, cache dan aset Releases tetap disimpan.

## Memeriksa dan memulihkan rilis

- Jalankan `bash ports/armv6/test-feature-tag.sh` dari akar repo untuk menguji keputusan penerbitan dengan riwayat Git sementara.
- Periksa tag, SHA dan delapan unduhan di [GitHub Releases](https://github.com/isutriadi/wordcraft-lite/releases) sebelum membersihkan artefak Actions. Setelah mengunduh semuanya dalam satu folder, jalankan `sha256sum -c SHA256SUMS.txt`. Membersihkan artefak Actions tidak menghapus aset rilis. Menghapus rilis atau asetnya akan menghilangkan salinan tersebut.
- Jika penerbitan gagal, periksa log, tag dan draf rilis sebelum mencoba ulang. Jangan pindahkan tag lama. Bila artefak kedaluwarsa, bangun ulang commit yang sama dan periksa hasilnya.
- Untuk penerbitan manual dari build sukses, buat cabang `release-lite/vX.Y.Z` dari commit yang diuji. Di cabang itu saja, isi `source` dan `run` pada [release.json](release.json) dengan SHA lengkap dan ID run. Push perubahan manifest untuk menerbitkan versi yang disetujui. Jalur ini menerima push Classic GUI pada cabang pengembangan atau main dan run manual pada main. Manifest tidak dipakai untuk penomoran otomatis.

## Jalur CLI tanpa GUI (v0.1.0)

Prarilis [v0.1.0](https://github.com/isutriadi/wordcraft-lite/releases/tag/v0.1.0) memakai workflow lain, [armv6.yml](../../.github/workflows/armv6.yml). Workflow itu membangun `wordcraft-cli` dan contoh `lite_docx` untuk `arm-unknown-linux-musleabihf`, memeriksa instruksi dan atribut ELF ARMv6, lalu menjalankannya di QEMU ARM1176. Jalankan dari tab Actions. Kosongkan `version` untuk build dan pemeriksaan saja. Isi `version` dengan tag baru untuk membuat tag dan prarilis berisi biner yang lolos pemeriksaan. Jalur ini tidak membangun editor GUI.
