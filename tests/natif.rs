//! Test end-to-end backend natif: kompilasi, lalu jalankan biner hasil.
//!
//! Perakit dan penulis ELF berada di dalam biner `svara`, sehingga test tidak
//! membutuhkan GNU `as`/`ld`.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn teks(byte: &[u8]) -> String {
    String::from_utf8_lossy(byte).into_owned()
}

struct Proyek {
    folder: PathBuf,
}

impl Proyek {
    fn baru(nama: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("svara-natif-uji-{}-{}", std::process::id(), nama));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("gagal membuat folder uji natif");
        Self { folder }
    }

    fn kompilasi(&self, sumber: &str) -> (Output, PathBuf) {
        self.kompilasi_ke(sumber, "program")
    }

    fn kompilasi_ke(&self, sumber: &str, nama: &str) -> (Output, PathBuf) {
        let jalur_sumber = self.folder.join("program.svr");
        fs::write(&jalur_sumber, sumber).expect("gagal menulis sumber uji");
        let biner = self.folder.join(nama);

        let keluaran = Command::new(env!("CARGO_BIN_EXE_svara"))
            .arg("native")
            .arg(&jalur_sumber)
            .arg("-o")
            .arg(&biner)
            .output()
            .expect("gagal menjalankan 'svara native'");

        (keluaran, biner)
    }
}

impl Drop for Proyek {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn jalankan_natif(nama: &str, sumber: &str) -> Output {
    let proyek = Proyek::baru(nama);
    let (kompilasi, biner) = proyek.kompilasi(sumber);

    assert!(
        kompilasi.status.success(),
        "kompilasi natif gagal: {}",
        teks(&kompilasi.stderr)
    );

    Command::new(&biner)
        .output()
        .expect("gagal menjalankan biner natif")
}

#[test]
fn biner_natif_mencetak_ekspresi_bulat() {
    let hasil = jalankan_natif("ekspresi", "cetak(1 + 2 * 3)\n");
    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "7\n");
}

#[test]
fn biner_natif_mendukung_variabel_dan_kontrol_alur() {
    let hasil = jalankan_natif(
        "kontrol",
        "variabel x = 10\n\
         x = x + 5\n\
         jika x > 10 { cetak(\"besar\", x) } selainnya { cetak(\"kecil\") }\n\
         variabel i = 0\n\
         selama i < 3 {\n\
             cetak(i)\n\
             i = i + 1\n\
         }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "besar 15\n0\n1\n2\n");
}

#[test]
fn biner_natif_mendukung_fungsi_dan_rekursi() {
    let hasil = jalankan_natif(
        "fungsi",
        "fungsi faktorial(n) {\n\
             jika n <= 1 { kembali 1 }\n\
             kembali n * faktorial(n - 1)\n\
         }\n\
         fungsi tambah(a, b) { kembali a + b }\n\
         cetak(faktorial(5))\n\
         cetak(tambah(20, 22))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "120\n42\n");
}

#[test]
fn biner_natif_mencetak_logika_dan_teks() {
    let hasil = jalankan_natif(
        "tipe",
        "cetak(benar, salah, 3 < 4, 2 == 2, tidak salah)\n\
         cetak(\"halo\", \"dunia\")\n\
         cetak(\"ñ☃\")\n\
         variabel hasil = 9 > 4 ? \"ya\" : \"tidak\"\n\
         cetak(hasil)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "benar salah benar benar benar\nhalo dunia\nñ☃\nya\n"
    );
}

#[test]
fn biner_natif_mendukung_aritmetika_bulat_dan_perulangan_c() {
    let hasil = jalankan_natif(
        "aritmetika",
        "cetak(8 / 2, 7 % 2, 2 ** 10, -8 / 2)\n\
         variabel total = 0\n\
         untuk variabel j = 0; j < 10; j = j + 1 {\n\
             jika j == 3 { lanjut }\n\
             jika j == 6 { hentikan }\n\
             total = total + j\n\
         }\n\
         cetak(\"total\", total)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "4 1 1024 -4\ntotal 12\n");
}

#[test]
fn biner_natif_memakai_fungsi_utama_sebagai_titik_masuk() {
    let hasil = jalankan_natif(
        "utama",
        "fungsi utama() {\n\
             cetak(\"dari utama\")\n\
             kembali 7\n\
         }\n",
    );

    assert_eq!(teks(&hasil.stdout), "dari utama\n");
    assert_eq!(hasil.status.code(), Some(7));
}

#[test]
fn biner_natif_menolak_fitur_di_luar_subset() {
    let proyek = Proyek::baru("ditolak");
    let (kompilasi, _) = proyek.kompilasi(
        "variabel f = fungsi(x) { kembali x }\n\
         cetak(f(1))\n",
    );

    assert!(!kompilasi.status.success());
    assert!(teks(&kompilasi.stderr).contains("belum didukung"));
}

#[test]
fn biner_natif_menolak_perbandingan_lintas_tipe() {
    let proyek = Proyek::baru("lintas-tipe");
    let (kompilasi, _) = proyek.kompilasi("cetak(1 == benar)\n");

    assert!(!kompilasi.status.success());
    assert!(teks(&kompilasi.stderr).contains("tipe yang sama"));
}

#[test]
fn contoh_natif_berjalan() {
    let jalur = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/natif.svr");
    let sumber = fs::read_to_string(jalur).expect("gagal membaca examples/natif.svr");
    let hasil = jalankan_natif("contoh", &sumber);

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "faktorial 5: 120\njumlah 1..10: 55\npangkat dan modulo: 8 2\n"
    );
}

#[test]
fn biner_natif_mendukung_pilih() {
    let hasil = jalankan_natif(
        "pilih",
        "pilih 2 {\n\
             kasus 1 { cetak(\"satu\") }\n\
             kasus 2, 3 { cetak(\"dua atau tiga\") }\n\
             selainnya { cetak(\"lain\") }\n\
         }\n\
         pilih \"b\" {\n\
             kasus \"a\" { cetak(\"A\") }\n\
             kasus \"b\" { cetak(\"B\") }\n\
         }\n\
         pilih 9 {\n\
             kasus 1 { cetak(\"x\") }\n\
             selainnya { cetak(\"default\") }\n\
         }\n\
         variabel i = 0\n\
         selama benar {\n\
             pilih i {\n\
                 kasus 2 { hentikan }\n\
                 selainnya { cetak(i) }\n\
             }\n\
             i = i + 1\n\
         }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "dua atau tiga\nB\ndefault\n0\n1\n");
}

#[test]
fn biner_natif_mendukung_panjang_dan_perbandingan_teks() {
    let hasil = jalankan_natif(
        "teks-lanjut",
        "cetak(panjang(\"halo\"), panjang(\"ñ☃\"))\n\
         cetak(\"a\" == \"a\", \"a\" != \"b\", \"a\" == \"b\")\n\
         cetak(\"apel\" < \"jeruk\", \"apel\" > \"jeruk\", \"apel\" <= \"apel\")\n\
         cetak(\"b\" >= \"a\", \"abc\" < \"abd\", \"ab\" < \"abc\", \"\" < \"a\")\n\
         variabel nama = \"Svara\"\n\
         cetak(nama == \"Svara\", panjang(nama))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "4 2\nbenar benar salah\nbenar salah benar\nbenar benar benar benar\nbenar 5\n"
    );
}

#[test]
fn biner_natif_mendukung_untuk_dalam_rentang() {
    let hasil = jalankan_natif(
        "rentang",
        "untuk i dalam rentang(3) { cetak(i) }\n\
         untuk j dalam rentang(2, 5) { cetak(j) }\n\
         untuk k dalam rentang(5, 0, -2) { cetak(k) }\n\
         untuk n dalam rentang(10) {\n\
             jika n == 1 { lanjut }\n\
             jika n == 3 { hentikan }\n\
             cetak(n)\n\
         }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "0\n1\n2\n2\n3\n4\n5\n3\n1\n0\n2\n");
}

#[test]
fn biner_natif_menolak_langkah_rentang_nol() {
    let hasil = jalankan_natif(
        "rentang-nol",
        "untuk i dalam rentang(0, 3, 0) { cetak(i) }\n",
    );

    assert_eq!(hasil.status.code(), Some(1));
    assert!(teks(&hasil.stderr).contains("langkah 'rentang' tidak boleh nol"));
}

#[test]
fn cli_native_mencetak_bantuan_lengkap() {
    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args(["native", "--help"])
        .output()
        .expect("gagal menjalankan 'svara native --help'");

    assert!(hasil.status.success());
    let bantuan = teks(&hasil.stdout);
    for kata in [
        "svara native",
        "--simpan-asm",
        "rentang",
        "pilih",
        "panjang",
    ] {
        assert!(bantuan.contains(kata), "bantuan tidak menyebut '{}'", kata);
    }
}

#[test]
fn cli_native_menolak_opsi_tanpa_nilai() {
    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args(["native", "-o"])
        .output()
        .expect("gagal menjalankan 'svara native -o'");

    assert_eq!(hasil.status.code(), Some(2));
    assert!(teks(&hasil.stderr).contains("membutuhkan jalur keluaran"));
}

#[test]
fn biner_natif_menggabungkan_teks() {
    let hasil = jalankan_natif(
        "gabung-teks",
        "cetak(\"Halo, \" + \"dunia\" + \"!\")\n\
         variabel nama = \"Svara\"\n\
         cetak(nama + \" \" + \"Core\", panjang(nama + \"!!\"))\n\
         cetak(\"\" + \"x\" + \"\")\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "Halo, dunia!\nSvara Core 7\nx\n");
}

#[test]
fn biner_natif_mendukung_ke_teks_dan_gabung_campuran() {
    let hasil = jalankan_natif(
        "ke-teks",
        "cetak(ke_teks(42), ke_teks(-7), ke_teks(0), ke_teks(benar), ke_teks(\"x\"))\n\
         cetak(\"hasil: \" + 42, \"nilai \" + -7)\n\
         cetak(3 + \"x\", benar + \"!\")\n\
         variabel total = 0\n\
         untuk i dalam rentang(4) { total = total + i }\n\
         cetak(\"total=\" + total, \"selesai\")\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "42 -7 0 benar x\nhasil: 42 nilai -7\n3x benar!\ntotal=6 selesai\n"
    );
}

#[test]
fn biner_natif_fungsi_mengembalikan_teks_dan_logika() {
    let hasil = jalankan_natif(
        "kembali-teks",
        "fungsi label(n) { kembali \"angka \" + n }\n\
         fungsi genap(n) { kembali n % 2 == 0 }\n\
         fungsi ulangi(n) {\n\
             jika n <= 0 { kembali \"\" }\n\
             kembali \"x\" + ulangi(n - 1)\n\
         }\n\
         fungsi bolak_balik(n) {\n\
             jika n <= 0 { kembali \"A\" }\n\
             kembali lain(n - 1)\n\
         }\n\
         fungsi lain(n) {\n\
             jika n <= 0 { kembali \"B\" }\n\
             kembali bolak_balik(n - 1)\n\
         }\n\
         cetak(label(3), genap(4), genap(5))\n\
         cetak(ulangi(4), panjang(ulangi(4)))\n\
         cetak(bolak_balik(3), bolak_balik(2))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "angka 3 benar salah\nxxxx 4\nB A\n");
}

#[test]
fn biner_natif_fungsi_menerima_teks_dan_logika() {
    let hasil = jalankan_natif(
        "parameter-tipe",
        "fungsi sambung(a, b) { kembali a + b }\n\
         fungsi ambil(kondisi, a, b) {\n\
             jika kondisi { kembali a }\n\
             kembali b\n\
         }\n\
         fungsi ulangi(teks, n) {\n\
             jika n <= 0 { kembali \"\" }\n\
             kembali teks + ulangi(teks, n - 1)\n\
         }\n\
         cetak(sambung(\"ha\", \"lo\"))\n\
         cetak(ambil(benar, \"ya\", \"tidak\"), ambil(salah, \"ya\", \"tidak\"))\n\
         cetak(ulangi(\"ab\", 3), panjang(ulangi(\"ab\", 3)))\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(teks(&hasil.stdout), "halo\nya tidak\nababab 6\n");
}

#[test]
fn biner_natif_menolak_argumen_bertipe_salah() {
    let proyek = Proyek::baru("argumen-tipe");
    let (kompilasi, _) = proyek.kompilasi(
        "fungsi tambah_satu(x) { kembali x + 1 }\n\
         cetak(tambah_satu(1), tambah_satu(\"a\"))\n",
    );

    assert!(!kompilasi.status.success());
    assert!(teks(&kompilasi.stderr).contains("dipanggil dengan tipe"));
}

#[test]
fn biner_natif_mendukung_daftar_bilangan() {
    let hasil = jalankan_natif(
        "daftar",
        "variabel a = [1, 2, 3]\n\
         cetak(a, panjang(a), a[0], a[-1])\n\
         a[1] = a[0] + a[2]\n\
         cetak(a)\n\
         variabel hampa = []\n\
         cetak(hampa, panjang(hampa))\n\
         fungsi jumlah(d) {\n\
             variabel total = 0\n\
             untuk i dalam rentang(panjang(d)) { total = total + d[i] }\n\
             kembali total\n\
         }\n\
         cetak(jumlah([4, 5, 6]))\n\
         fungsi buat() { kembali [7, 8] }\n\
         cetak(buat()[1], panjang(buat()))\n\
         fungsi ubah(d) { d[0] = 99 }\n\
         ubah(a)\n\
         cetak(a)\n\
         untuk x dalam [10, 20, 30] { cetak(x) }\n\
         variabel jumlah_indeks = 0\n\
         untuk i, y dalam a { jumlah_indeks = jumlah_indeks + i + y }\n\
         cetak(jumlah_indeks)\n\
         variabel d = [1, 2, 3]\n\
         untuk z dalam d {\n\
             jika z == 1 { d[1] = 99 }\n\
             cetak(z)\n\
         }\n\
         cetak(d)\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(
        teks(&hasil.stdout),
        "[1, 2, 3] 3 1 3\n[1, 4, 3]\n[] 0\n15\n8 2\n[99, 4, 3]\n10\n20\n30\n109\n1\n2\n3\n[1, 99, 3]\n"
    );
}

#[test]
fn biner_natif_mengindeks_teks_dan_kode_karakter() {
    let hasil = jalankan_natif(
        "teks-karakter",
        "variabel s = \"héllo\"\n\
         cetak(s[0], s[1], s[-1], panjang(s))\n\
         cetak(kode_karakter(s), kode_karakter(\"é\"), kode_karakter(\"\"))\n\
         cetak(karakter(104), karakter(233), karakter(128512), panjang(karakter(128512)))\n\
         cetak(karakter(0))\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(teks(&hasil.stdout), "h é o 5\n104 233 -1\nh é 😀 1\n\0\n");
}

#[test]
fn biner_natif_menolak_indeks_teks_di_luar_batas() {
    let hasil = jalankan_natif("teks-luar", "cetak(\"abc\"[3])\n");

    assert_eq!(hasil.status.code(), Some(1));
    assert!(teks(&hasil.stderr).contains("indeks teks di luar batas"));
}

#[test]
fn biner_natif_menolak_kode_karakter_tidak_valid() {
    let hasil = jalankan_natif("kode-karakter", "cetak(karakter(1114112))\n");

    assert_eq!(hasil.status.code(), Some(1));
    assert!(teks(&hasil.stderr).contains("di luar jangkauan Unicode"));
}

#[test]
fn biner_natif_mendukung_variabel_global() {
    let hasil = jalankan_natif(
        "global",
        "variabel hitung = 0\n\
         variabel nama = \"svara\"\n\
         variabel data = [1, 2, 3]\n\
         variabel aktif = benar\n\
         tetap batas = 3\n\
         fungsi naikkan() {\n\
             hitung = hitung + 1\n\
             kembali hitung\n\
         }\n\
         fungsi label() { kembali nama + \"-\" + hitung }\n\
         fungsi rata() {\n\
             variabel total = 0\n\
             untuk x dalam data { total = total + x }\n\
             kembali total\n\
         }\n\
         naikkan()\n\
         naikkan()\n\
         cetak(label(), rata(), aktif, batas)\n\
         data[0] = 10\n\
         cetak(data)\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(teks(&hasil.stdout), "svara-2 6 benar 3\n[10, 2, 3]\n");
}

#[test]
fn biner_natif_menginisialisasi_global_sebelum_utama() {
    let hasil = jalankan_natif(
        "global-utama",
        "variabel hitung = 4\n\
         variabel nama = \"svara\"\n\
         fungsi utama() {\n\
             cetak(\"utama\", hitung, nama)\n\
             kembali 0\n\
         }\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(teks(&hasil.stdout), "utama 4 svara\n");
}

#[test]
fn biner_natif_menolak_global_bertipe_campur() {
    let proyek = Proyek::baru("global-campur");
    let (kompilasi, _) = proyek.kompilasi("variabel g = 1\ng = \"teks\"\n");

    assert!(!kompilasi.status.success());
    assert!(teks(&kompilasi.stderr).contains("variabel 'g'"));
}

#[test]
fn biner_natif_memotong_teks_dan_daftar() {
    let hasil = jalankan_natif(
        "potong",
        "cetak(potong(\"halo dunia\", 0, 4))\n\
         cetak(potong(\"halo dunia\", 5))\n\
         cetak(potong(\"halo\", -2))\n\
         cetak(potong(\"héllo\", 1, 3))\n\
         cetak(potong([1, 2, 3, 4, 5], 1, 3))\n\
         cetak(potong([1, 2, 3, 4, 5], -2))\n\
         cetak(potong([], 0))\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(
        teks(&hasil.stdout),
        "halo\ndunia\nlo\nél\n[2, 3]\n[4, 5]\n[]\n"
    );
}

#[test]
fn biner_natif_menolak_potong_di_luar_batas() {
    let hasil = jalankan_natif("potong-luar", "cetak(potong(\"abc\", 0, 9))\n");

    assert_eq!(hasil.status.code(), Some(1));
    assert!(teks(&hasil.stderr).contains("posisi potong di luar batas"));
}

#[test]
fn biner_natif_menolak_indeks_di_luar_batas() {
    let hasil = jalankan_natif(
        "indeks-luar",
        "variabel a = [1, 2]\n\
         cetak(a[2])\n",
    );

    assert_eq!(hasil.status.code(), Some(1));
    assert!(teks(&hasil.stderr).contains("indeks daftar di luar batas"));
}

#[test]
fn biner_natif_menggabung_daftar_teks() {
    let hasil = jalankan_natif(
        "gabung",
        "cetak(gabung([\"a\", \"b\", \"c\"], \", \"))\n\
         cetak(gabung([], \"-\"))\n\
         cetak(gabung([\"satu\"], \"-\"))\n\
         variabel bagian = [\"x\", \"y\"]\n\
         cetak(gabung(bagian, \"\"))\n\
         cetak(gabung([\"\", \"b\"], \"|\"))\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(teks(&hasil.stdout), "a, b, c\n\nsatu\nxy\n|b\n");
}

#[test]
fn biner_natif_mencari_dan_memeriksa_teks() {
    let hasil = jalankan_natif(
        "cari-teks",
        "cetak(berisi(\"halo dunia\", \"dunia\"), berisi(\"halo\", \"x\"), berisi(\"abc\", \"\"))\n\
         cetak(mulai_dengan(\"svara\", \"sv\"), mulai_dengan(\"svara\", \"ara\"), mulai_dengan(\"sv\", \"svara\"))\n\
         cetak(berakhir_dengan(\"svara\", \"ara\"), berakhir_dengan(\"svara\", \"sv\"), berakhir_dengan(\"a\", \"aba\"))\n\
         cetak(cari(\"halo dunia\", \"dunia\"), cari(\"halo\", \"x\"), cari(\"halo\", \"\"), cari(\"héllo\", \"llo\"))\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(
        teks(&hasil.stdout),
        "benar salah benar\n\
         benar salah salah\n\
         benar salah salah\n\
         5 -1 0 2\n"
    );
}

#[test]
fn biner_natif_mengulang_karakter_teks() {
    let hasil = jalankan_natif(
        "untuk-teks",
        "untuk c dalam \"halo\" { cetak(c) }\n\
         variabel kata = \"abc\"\n\
         untuk i, c dalam kata { cetak(i, c) }\n\
         variabel total = \"\"\n\
         untuk c dalam \"Svara\" { total = total + c + \".\" }\n\
         cetak(total)\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(
        teks(&hasil.stdout),
        "h\na\nl\no\n0 a\n1 b\n2 c\nS.v.a.r.a.\n"
    );
}

#[test]
fn biner_natif_memakai_ulang_nama_di_blok_bersaudara() {
    let hasil = jalankan_natif(
        "lingkup-bersaudara",
        "jika benar {\n\
             variabel x = 1\n\
             cetak(x)\n\
         }\n\
         jika benar {\n\
             variabel x = 2\n\
             cetak(x)\n\
         }\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(teks(&hasil.stdout), "1\n2\n");
}

#[test]
fn biner_natif_menolak_daftar_campuran() {
    let proyek = Proyek::baru("daftar-campuran");
    let (kompilasi, _) = proyek.kompilasi("cetak([1, \"dua\"])\n");

    assert!(!kompilasi.status.success());
    assert!(teks(&kompilasi.stderr).contains("harus homogen"));
}

#[test]
fn biner_natif_mendukung_daftar_teks() {
    let hasil = jalankan_natif(
        "daftar-teks",
        "variabel d = [\"a\", \"b\", \"c\"]\n\
         cetak(d, panjang(d), d[0], d[-1])\n\
         d[1] = \"B\"\n\
         cetak(d)\n\
         untuk x dalam d { cetak(x) }\n\
         cetak(potong(d, 1, 2))\n",
    );

    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(
        teks(&hasil.stdout),
        "[\"a\", \"b\", \"c\"] 3 a c\n\
         [\"a\", \"B\", \"c\"]\n\
         a\n\
         B\n\
         c\n\
         [\"B\"]\n"
    );
}

#[test]
fn biner_natif_membaca_dan_menulis_berkas() {
    let proyek = Proyek::baru("berkas");
    let jalur = proyek.folder.join("catatan.txt");
    let jalur = jalur.display().to_string();
    let sumber = format!(
        "impor \"svara:berkas\"\n\
         cetak(berkas_ada(\"{jalur}\"))\n\
         berkas_tulis(\"{jalur}\", \"halo\\nbaris\")\n\
         cetak(berkas_ada(\"{jalur}\"))\n\
         variabel isi = berkas_baca(\"{jalur}\")\n\
         cetak(isi, panjang(isi))\n\
         berkas_tambah(\"{jalur}\", \"!\")\n\
         cetak(berkas_baca(\"{jalur}\"))\n"
    );

    let (kompilasi, biner) = proyek.kompilasi(&sumber);
    assert!(
        kompilasi.status.success(),
        "kompilasi gagal: {}",
        teks(&kompilasi.stderr)
    );

    let hasil = Command::new(&biner)
        .output()
        .expect("gagal menjalankan biner berkas");
    assert!(hasil.status.success(), "{}", teks(&hasil.stderr));
    assert_eq!(
        teks(&hasil.stdout),
        "salah\nbenar\nhalo\nbaris 10\nhalo\nbaris!\n"
    );
}

#[test]
fn biner_natif_menghentikan_berkas_yang_tidak_ada() {
    let proyek = Proyek::baru("berkas-hilang");
    let jalur = proyek.folder.join("tidak-ada.txt");
    let jalur = jalur.display().to_string();
    let sumber = format!(
        "impor \"svara:berkas\"\n\
         cetak(berkas_baca(\"{jalur}\"))\n"
    );

    let (kompilasi, biner) = proyek.kompilasi(&sumber);
    assert!(kompilasi.status.success(), "{}", teks(&kompilasi.stderr));

    let hasil = Command::new(&biner)
        .output()
        .expect("gagal menjalankan biner berkas");
    assert_eq!(hasil.status.code(), Some(1));
    assert!(teks(&hasil.stderr).contains("gagal membaca berkas"));
}

#[test]
fn biner_natif_mewajibkan_impor_modul_berkas() {
    let proyek = Proyek::baru("berkas-tanpa-impor");
    let (kompilasi, _) = proyek.kompilasi("cetak(berkas_baca(\"x\"))\n");

    assert!(!kompilasi.status.success());
    assert!(teks(&kompilasi.stderr).contains("membutuhkan 'impor \"svara:berkas\"'"));
}

#[test]
fn biner_natif_menolak_modul_tidak_dikenal() {
    let proyek = Proyek::baru("modul-asing");
    let (kompilasi, _) = proyek.kompilasi("impor \"svara:json\"\ncetak(1)\n");

    assert!(!kompilasi.status.success());
    assert!(teks(&kompilasi.stderr).contains("hanya 'svara:berkas'"));
}

#[test]
fn biner_natif_menolak_kembali_bertipe_campur() {
    let proyek = Proyek::baru("kembali-campur");
    let (kompilasi, _) = proyek.kompilasi(
        "fungsi rusak(x) {\n\
             jika x > 0 { kembali 1 }\n\
             kembali \"nol\"\n\
         }\n\
         cetak(rusak(1))\n",
    );

    assert!(!kompilasi.status.success());
    assert!(teks(&kompilasi.stderr).contains("semua 'kembali' harus bertipe sama"));
}

#[test]
fn biner_natif_menolak_kembali_tak_terurai() {
    let proyek = Proyek::baru("kembali-tak-terurai");
    let (kompilasi, _) = proyek.kompilasi(
        "fungsi a() { kembali b() }\n\
         fungsi b() { kembali a() }\n\
         cetak(a())\n",
    );

    assert!(!kompilasi.status.success());
    assert!(teks(&kompilasi.stderr).contains("tidak dapat menyimpulkan tipe kembali"));
}

#[test]
fn biner_natif_membuat_folder_keluaran() {
    let proyek = Proyek::baru("folder-keluaran");
    let (kompilasi, biner) = proyek.kompilasi_ke("cetak(7)\n", "sub/dir/program");

    assert!(
        kompilasi.status.success(),
        "kompilasi gagal: {}",
        teks(&kompilasi.stderr)
    );
    assert!(biner.is_file());

    let hasil = Command::new(&biner)
        .output()
        .expect("gagal menjalankan biner hasil");
    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "7\n");
}

#[test]
fn biner_natif_menghentikan_arena_teks_yang_habis() {
    let hasil = jalankan_natif(
        "arena-habis",
        "variabel s = \"x\"\n\
         untuk i dalam rentang(25) { s = s + s }\n\
         cetak(s)\n",
    );

    assert_eq!(hasil.status.code(), Some(1));
    assert!(teks(&hasil.stderr).contains("arena teks habis"));
}

#[test]
fn biner_natif_memotong_pembagian_ke_arah_nol() {
    let hasil = jalankan_natif(
        "pembagian-bulat",
        "cetak(7 / 2, -7 / 2, 7 / -2, -7 % 2, 2 ** -1)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "3 -3 -3 -1 1\n");
}

#[test]
fn biner_natif_deterministik() {
    let proyek = Proyek::baru("deterministik");
    let sumber = "fungsi kuadrat(x) { kembali x * x }\ncetak(kuadrat(9))\n";

    let (kompilasi_a, biner_a) = proyek.kompilasi_ke(sumber, "program-a");
    let (kompilasi_b, biner_b) = proyek.kompilasi_ke(sumber, "program-b");

    assert!(
        kompilasi_a.status.success(),
        "kompilasi pertama gagal: {}",
        teks(&kompilasi_a.stderr)
    );
    assert!(
        kompilasi_b.status.success(),
        "kompilasi kedua gagal: {}",
        teks(&kompilasi_b.stderr)
    );

    let isi_a = fs::read(&biner_a).expect("gagal membaca biner pertama");
    let isi_b = fs::read(&biner_b).expect("gagal membaca biner kedua");
    assert_eq!(
        isi_a, isi_b,
        "kompilasi sumber yang sama harus menghasilkan biner identik"
    );
}

#[test]
fn biner_natif_melaporkan_pembagian_dengan_nol() {
    let hasil = jalankan_natif("bagi-nol", "cetak(1 / 0)\n");
    assert!(!hasil.status.success());
    assert_eq!(hasil.status.code(), Some(1));
    assert!(teks(&hasil.stderr).contains("pembagian dengan nol"));
}
#[test]
fn biner_natif_mendukung_struct_pointer_dan_array_tetap() {
    let sumber = "\
struct Titik {\n\
    x: i64\n\
    y: i64\n\
}\n\
struct Garis {\n\
    awal: Titik\n\
    akhir: Titik\n\
}\n\
fungsi utama() -> i64 {\n\
    variabel g: Garis = Garis {\n\
        awal: Titik { x: 1, y: 2 },\n\
        akhir: Titik { x: 30, y: 40 }\n\
    }\n\
    cetak(g.awal.x, g.awal.y)\n\
    cetak(g.akhir.x, g.akhir.y)\n\
    variabel p: *Titik = &g.akhir\n\
    p.x = 7\n\
    cetak(g.akhir.x)\n\
    variabel arr: [3]i64 = [10, 20, 30]\n\
    variabel q: *i64 = &arr[1]\n\
    *q = 99\n\
    cetak(arr[0], arr[1], arr[2])\n\
    variabel buf: [4]u8 = [65, 66, 67, 0]\n\
    cetak(buf[0], buf[1], buf[2])\n\
    kembali 0\n\
}\n";

    let hasil = jalankan_natif("f2-struct", sumber);
    assert!(
        hasil.status.success(),
        "biner F2 gagal: {}",
        teks(&hasil.stderr)
    );
    assert_eq!(teks(&hasil.stdout), "1 2\n30 40\n7\n10 99 30\n65 66 67\n");
}
#[test]
fn biner_natif_mendukung_syscall_berkas_langsung() {
    let proyek = Proyek::baru("f2-syscall-berkas");
    let jalur = proyek.folder.join("catatan.txt");
    let sumber = format!(
        "fungsi utama() -> i64 {{\n\
         variabel fd: i64 = buka(\"{jalur}\", 65, 420)\n\
         variabel pesan: [4]u8 = [72, 105, 33, 10]\n\
         tulis(fd, pesan, 4)\n\
         tutup(fd)\n\
         variabel fd2: i64 = buka(\"{jalur}\", 0, 0)\n\
         variabel buf: [4]u8 = 0\n\
         variabel n: i64 = baca(fd2, buf, 4)\n\
         tutup(fd2)\n\
         cetak(n, buf[0], buf[1], buf[2], buf[3])\n\
         kembali 0\n\
         }}\n",
        jalur = jalur.display()
    );

    let (kompilasi, biner) = proyek.kompilasi(&sumber);
    assert!(
        kompilasi.status.success(),
        "kompilasi syscall berkas gagal: {}",
        teks(&kompilasi.stderr)
    );
    let hasil = Command::new(&biner)
        .output()
        .expect("gagal menjalankan biner syscall berkas");
    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "4 72 105 33 10\n");
    assert_eq!(fs::read(&jalur).expect("berkas hasil tidak ada"), b"Hi!\n");
}
#[test]
fn biner_natif_mendukung_mmap_dan_arena() {
    let sumber = "\
fungsi utama() -> i64 {\n\
    variabel p: *u8 = alok(16)\n\
    variabel i: i64 = 0\n\
    selama i < 16 {\n\
        *(p + i) = 65 + i\n\
        i = i + 1\n\
    }\n\
    cetak(*p, *(p + 3))\n\
    variabel m: *u8 = mmap(0, 4096, 3, 34, 0, 0)\n\
    *m = 200\n\
    *(m + 1) = 201\n\
    cetak(*m, *(m + 1))\n\
    kembali 0\n\
}\n";

    let hasil = jalankan_natif("f2-mmap", sumber);
    assert!(
        hasil.status.success(),
        "biner mmap gagal: {}",
        teks(&hasil.stderr)
    );
    assert_eq!(teks(&hasil.stdout), "65 68\n200 201\n");
}
#[test]
fn biner_natif_adalah_elf64_tanpa_interpreter_dinamis() {
    let proyek = Proyek::baru("f2-elf");
    let (kompilasi, biner) = proyek.kompilasi("cetak(1)\n");
    assert!(kompilasi.status.success());
    let isi = fs::read(&biner).expect("gagal membaca biner ELF");
    assert_eq!(&isi[..4], b"\x7fELF");
    assert_eq!(isi[4], 2, "biner harus ELF64");
    assert_eq!(u16::from_le_bytes([isi[16], isi[17]]), 2, "harus ET_EXEC");
    assert!(
        !isi.windows(9).any(|jendela| jendela == b"ld-linux"),
        "biner tidak boleh menautkan interpreter dinamis"
    );
}

#[test]
fn biner_natif_membaca_argumen_dan_chmod() {
    use std::os::unix::fs::PermissionsExt;

    let proyek = Proyek::baru("argumen-chmod");
    let target = proyek.folder.join("target.txt");
    fs::write(&target, "x").expect("gagal menulis berkas target");

    let sumber = "fungsi utama() -> i64 {\n\
         jika jumlah_argumen() < 2 { kembali 2 }\n\
         variabel jalur = argumen_mentah(1)\n\
         variabel fd = buka(jalur, 0, 0)\n\
         jika fd < 0 { kembali 3 }\n\
         tutup(fd)\n\
         kembali chmod(jalur, 493)\n\
     }\n";
    let (kompilasi, biner) = proyek.kompilasi(sumber);
    assert!(
        kompilasi.status.success(),
        "kompilasi gagal: {}",
        teks(&kompilasi.stderr)
    );

    let hasil = Command::new(&biner)
        .arg(&target)
        .output()
        .expect("gagal menjalankan biner");
    assert!(
        hasil.status.success(),
        "kode keluar {:?}",
        hasil.status.code()
    );

    let mode = fs::metadata(&target)
        .expect("gagal membaca metadata target")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o755);
}

#[test]
fn biner_natif_mendukung_kembali_kosong_dan_kontrol_perulangan() {
    let sumber = "\
struct P { x: i64 y: i64 }\n\
fungsi isi(p: *P) -> kosong {\n\
    p.x = 1\n\
    kembali\n\
}\n\
fungsi utama() -> i64 {\n\
    variabel p: *P = mmap(0, 16, 3, 34, -1, 0)\n\
    isi(p)\n\
    variabel i: i64 = 0\n\
    variabel total: i64 = 0\n\
    selama i < 10 {\n\
        i = i + 1\n\
        jika i == 3 { lanjut }\n\
        jika i == 7 { hentikan }\n\
        total = total + i\n\
    }\n\
    kembali total + p.x\n\
}\n";

    let hasil = jalankan_natif("f3-kosong-perulangan", sumber);
    assert_eq!(hasil.status.code(), Some(19));
}

#[test]
fn biner_natif_mendukung_immediate_movabs() {
    let hasil = jalankan_natif("movabs", "cetak(1099511627776, 4294967296)\n");
    assert!(
        hasil.status.success(),
        "biner movabs gagal: {}",
        teks(&hasil.stderr)
    );
    assert_eq!(teks(&hasil.stdout), "1099511627776 4294967296\n");
}

#[test]
fn biner_natif_menskalakan_aritmetika_penunjuk() {
    let sumber = "\
struct Pasangan { kiri: i64 kanan: i64 }\n\
fungsi utama() -> i64 {\n\
    variabel p: *Pasangan = mmap(0, 4096, 3, 34, -1, 0)\n\
    variabel q: *Pasangan = p + 1\n\
    variabel r: *Pasangan = p + 3\n\
    variabel jarak: i64 = r - q\n\
    p.kiri = 7\n\
    p.kanan = 11\n\
    q.kiri = 13\n\
    variabel daftar: *i64 = mmap(0, 4096, 3, 34, -1, 0)\n\
    variabel i: i64 = 0\n\
    selama i < 5 {\n\
        *(daftar + i) = i + 1\n\
        i = i + 1\n\
    }\n\
    variabel akhir: *i64 = daftar + 4\n\
    cetak(p.kiri, p.kanan, q.kiri, jarak, *(akhir - 1))\n\
    kembali 0\n\
}\n";

    let hasil = jalankan_natif("f3-aritmetika-penunjuk", sumber);
    assert!(
        hasil.status.success(),
        "biner aritmetika penunjuk gagal: {}",
        teks(&hasil.stderr)
    );
    assert_eq!(teks(&hasil.stdout), "7 11 13 2 4\n");
}

#[test]
fn biner_natif_memendekkan_logika_dengan_penunjuk_nol() {
    let sumber = "\
fungsi utama() -> i64 {\n\
    variabel p: *i64 = ke_penunjuk(0)\n\
    variabel total: i64 = 0\n\
    jika p == ke_penunjuk(0) atau *p == 9 { total = total + 3 }\n\
    jika p != ke_penunjuk(0) dan *p == 9 { total = total + 50 }\n\
    kembali total\n\
}\n";

    let hasil = jalankan_natif("f3-logika-pendek", sumber);
    assert_eq!(
        hasil.status.code(),
        Some(3),
        "logika dan/atau harus berhenti sebelum dereferensi penunjuk nol"
    );
}

#[test]
fn biner_natif_menerima_kembali_penunjuk_kompatibel() {
    let sumber = "\
struct Titik { x: i64 y: i64 }\n\
fungsi ambil_titik(aktif: bool, p: *Titik) -> *Titik {\n\
    jika aktif { kembali p }\n\
    kembali ke_penunjuk(0)\n\
}\n\
fungsi utama() -> i64 {\n\
    variabel p: *Titik = mmap(0, 16, 3, 34, -1, 0)\n\
    p.x = 9\n\
    variabel q: *Titik = ambil_titik(benar, p)\n\
    variabel r: *Titik = ambil_titik(salah, p)\n\
    jika r == ke_penunjuk(0) { kembali q.x }\n\
    kembali 1\n\
}\n";

    let hasil = jalankan_natif("f3-kembali-penunjuk", sumber);
    assert_eq!(hasil.status.code(), Some(9));
}
