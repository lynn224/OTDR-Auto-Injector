# OTDR Auto Injector — Bootstrap v3

Paket bootstrap otomatis dari Termux: membuat private GitHub repository, mengunggah workspace Rust dan fixture yang tersedia, membuat Codespace, menjalankan CI, mengambil log, lalu menghentikan Codespace.

## Isi data yang disertakan

`fixtures/OTDR_Main_Feeder_SEG02_Completed.xlsx` adalah workbook hasil selesai/audit yang berhasil dipulihkan dari Library. Dipakai sebagai **referensi hasil**, bukan sebagai sumber pengukuran mentah. SHA-256 dan ukuran ada di `fixtures/dataset_manifest.json`.

**Penting: fixture belum lengkap.** Arsip SOR 288 file, dua Event Table, dan template kosong `OTDR_Summary_1310_1550_Kosong.xlsx` tidak tersedia sebagai file mentah pada lingkungan pembuatan paket ini. Saya tidak membuat data palsu atau merekonstruksi SOR dari workbook selesai. Installer mengunggah workbook referensi yang ada dan manifest menyebutkan kekurangan tersebut. Karena itu, CI ini menguji workspace, abstention safety, dan integritas fixture; belum menguji parsing SOR nyata atau injeksi Excel end-to-end.

## Cara menjalankan

1. Ekstrak ZIP di Termux, misalnya ke `~/storage/downloads`.
2. Jalankan: `bash termux_install.sh`
3. PAT diminta tersembunyi. Untuk membuat repository baru, fine-grained PAT harus memiliki **Repository creation: write** (atau Administration: write). Untuk Codespaces, perlu **Codespaces: write**. Contents: write juga diperlukan untuk push isi repo.
4. Installer membuat repo privat dengan nama `OTDR-Auto-Injector`, push semua file, membuat Codespace, menjalankan CI, mengambil log, dan menghentikan Codespace. Nama dapat diganti: `OTDR_REPO_NAME=OTDR-Auto-Injector-Dev bash termux_install.sh`.

PAT tidak ditulis ke file atau remote URL. Jangan pernah menempelkan PAT ke chat. Pembuatan repository otomatis membutuhkan izin yang lebih luas; gunakan token khusus, batasi masa berlaku, dan cabut setelah bootstrap jika tidak diperlukan lagi.

## Batasan implementasi saat ini

Rust workspace sengaja berupa kerangka yang dapat dikompilasi. `parse_sor` dan `inject_workbook` mengembalikan `NotImplemented`, bukan mengeluarkan nilai rekaan. Parser SOR vendor dan Excel injection belum diklaim selesai. Copilot extension dicantumkan di devcontainer, tetapi aktivasi/kuota Copilot Free bergantung pada akun GitHub dan tidak dijamin oleh installer.
