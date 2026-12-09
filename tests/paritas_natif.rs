//! Uji paritas antara interpreter dan backend natif M1.
//!
//! Setiap program dijalankan dua kali: lewat interpreter (`svara run`) dan
//! sebagai biner hasil `svara native`. Keluaran standar keduanya harus sama.
//! Program sengaja hanya memakai irisan fitur yang semantiknya identik.
//!
//! Pembagian dan pangkat dengan eksponen negatif tidak diuji di sini karena
//! interpreter memakai `f64`, sedangkan natif memakai `i64`. Perbedaan itu
//! didokumentasikan di `docs/native/README.md` dan diuji terpisah di
//! `tests/natif.rs`.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn teks(byte: &[u8]) -> String {
    String::from_utf8_lossy(byte).into_owned()
}

fn perkakas_tersedia() -> bool {
    let cek = |nama: &str| {
        Command::new(nama)
            .arg("--version")
            .output()
            .is_ok_and(|keluaran| keluaran.status.success())
    };
    cek("as") && cek("ld")
}

fn jalankan(biner: &std::path::Path) -> Output {
    Command::new(biner)
        .output()
        .unwrap_or_else(|e| panic!("gagal menjalankan '{}': {}", biner.display(), e))
}

fn urai(nama: &str, program: &str) {
    if !perkakas_tersedia() {
        eprintln!("dilewati: 'as' dan 'ld' tidak tersedia");
        return;
    }

    let folder: PathBuf =
        std::env::temp_dir().join(format!("svara-paritas-{}-{}", std::process::id(), nama));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("gagal membuat folder paritas");

    let sumber = folder.join("program.svr");
    fs::write(&sumber, program).expect("gagal menulis sumber paritas");

    let interpreter = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("run")
        .arg(&sumber)
        .output()
        .expect("gagal menjalankan interpreter");

    let biner = folder.join("program");
    let kompilasi = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("native")
        .arg(&sumber)
        .arg("-o")
        .arg(&biner)
        .output()
        .expect("gagal menjalankan 'svara native'");

    assert!(
        kompilasi.status.success(),
        "kompilasi '{}' gagal: {}",
        nama,
        teks(&kompilasi.stderr)
    );

    let native = jalankan(&biner);
    assert!(
        interpreter.status.success(),
        "interpreter '{}' gagal: {}",
        nama,
        teks(&interpreter.stderr)
    );
    assert!(
        native.status.success(),
        "biner '{}' gagal: {}",
        nama,
        teks(&native.stderr)
    );

    assert_eq!(
        teks(&interpreter.stdout),
        teks(&native.stdout),
        "keluaran interpreter dan natif berbeda untuk program '{}'",
        nama
    );

    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn paritas_aritmetika_dan_perbandingan() {
    urai(
        "aritmetika",
        "cetak(1 + 2 * 3, (1 + 2) * 3, 10 - 4 / 2, 2 ** 8, 17 % 5, -3 * -4)\n\
         cetak(1 < 2, 2 <= 2, 3 > 4, 4 >= 4, 5 == 5, 5 != 5)\n\
         cetak(benar dan salah, benar atau salah, tidak salah)\n",
    );
}

#[test]
fn paritas_kontrol_alur() {
    urai(
        "kontrol",
        "variabel total = 0\n\
         untuk variabel i = 0; i < 10; i = i + 1 {\n\
             jika i == 3 { lanjut }\n\
             jika i == 7 { hentikan }\n\
             total = total + i\n\
         }\n\
         cetak(total)\n\
         variabel n = 0\n\
         selama n < 3 {\n\
             cetak(n)\n\
             n = n + 1\n\
         }\n\
         cetak(total > 10 ? \"besar\" : \"kecil\")\n",
    );
}

#[test]
fn paritas_fungsi_dan_rekursi() {
    urai(
        "fungsi",
        "fungsi faktorial(n) {\n\
             jika n <= 1 { kembali 1 }\n\
             kembali n * faktorial(n - 1)\n\
         }\n\
         fungsi fibonacci(n) {\n\
             jika n < 2 { kembali n }\n\
             kembali fibonacci(n - 1) + fibonacci(n - 2)\n\
         }\n\
         cetak(faktorial(6), fibonacci(10))\n",
    );
}

#[test]
fn paritas_teks() {
    urai(
        "teks",
        "cetak(panjang(\"halo\"), panjang(\"ñ☃\"), panjang(\"\"))\n\
         cetak(\"apel\" == \"apel\", \"apel\" != \"jeruk\", \"apel\" < \"jeruk\")\n\
         cetak(\"b\" >= \"a\", \"abc\" < \"abd\", \"ab\" < \"abc\", \"\" < \"a\")\n\
         variabel nama = \"Svara\"\n\
         cetak(nama, nama == \"Svara\", panjang(nama))\n\
         cetak(\"Halo, \" + \"dunia\" + \"!\", panjang(\"a\" + \"bc\"))\n\
         cetak(ke_teks(42), ke_teks(-7), ke_teks(benar))\n\
         cetak(\"hasil: \" + 42, 3 + \"x\", benar + \"!\")\n\
         fungsi label(n) { kembali \"angka \" + n }\n\
         fungsi genap(n) { kembali n % 2 == 0 }\n\
         cetak(label(5), genap(6), genap(7))\n\
         fungsi sambung(a, b) { kembali a + b }\n\
         fungsi ambil(kondisi, a, b) {\n\
             jika kondisi { kembali a }\n\
             kembali b\n\
         }\n\
         cetak(sambung(\"ha\", \"lo\"), ambil(benar, \"ya\", \"tidak\"))\n",
    );
}

#[test]
fn paritas_daftar_bilangan() {
    urai(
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
}

#[test]
fn paritas_daftar_teks() {
    urai(
        "daftar-teks",
        "variabel kata = [\"satu\", \"dua\", \"tiga\"]\n\
         cetak(kata, panjang(kata), kata[0], kata[-1])\n\
         kata[1] = \"Dua\"\n\
         cetak(kata)\n\
         untuk x dalam kata { cetak(x) }\n\
         cetak(potong(kata, 1, 2))\n\
         fungsi pertama(d) { kembali d[0] }\n\
         fungsi ganti(d) {\n\
             d[0] = \"ubah\"\n\
             kembali d\n\
         }\n\
         cetak(pertama(kata))\n\
         cetak(ganti(kata))\n",
    );
}

#[test]
fn paritas_pencarian_teks() {
    urai(
        "cari-teks",
        "cetak(berisi(\"halo dunia\", \"dunia\"), berisi(\"halo\", \"x\"), berisi(\"abc\", \"\"))\n\
         cetak(mulai_dengan(\"svara\", \"sv\"), mulai_dengan(\"svara\", \"ara\"), mulai_dengan(\"sv\", \"svara\"))\n\
         cetak(berakhir_dengan(\"svara\", \"ara\"), berakhir_dengan(\"svara\", \"sv\"), berakhir_dengan(\"a\", \"aba\"))\n\
         cetak(cari(\"halo dunia\", \"dunia\"), cari(\"halo\", \"x\"), cari(\"halo\", \"\"), cari(\"héllo\", \"llo\"))\n",
    );
}

#[test]
fn paritas_gabung_daftar_teks() {
    urai(
        "gabung",
        "cetak(gabung([\"a\", \"b\", \"c\"], \", \"))\n\
         cetak(gabung([], \"-\"))\n\
         cetak(gabung([\"satu\"], \"-\"))\n\
         variabel bagian = [\"x\", \"y\"]\n\
         cetak(gabung(bagian, \"\"))\n\
         cetak(gabung([\"\", \"b\"], \"|\"))\n",
    );
}

#[test]
fn paritas_iterasi_karakter_teks() {
    urai(
        "untuk-teks",
        "untuk c dalam \"halo\" { cetak(c) }\n\
         variabel kata = \"abc\"\n\
         untuk i, c dalam kata { cetak(i, c) }\n\
         variabel total = \"\"\n\
         untuk c dalam \"Svara\" { total = total + c + \".\" }\n\
         cetak(total)\n",
    );
}

#[test]
fn paritas_variabel_global() {
    urai(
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
}

#[test]
fn paritas_teks_dan_kode_karakter() {
    urai(
        "teks-karakter",
        "variabel s = \"héllo\"\n\
         cetak(s[0], s[1], s[-1], panjang(s))\n\
         cetak(kode_karakter(s), kode_karakter(\"é\"), kode_karakter(\"\"))\n\
         cetak(karakter(104), karakter(233), karakter(128512), panjang(karakter(128512)))\n\
         cetak(karakter(0))\n",
    );
}

#[test]
fn paritas_potong() {
    urai(
        "potong",
        "cetak(potong(\"halo dunia\", 0, 4))\n\
         cetak(potong(\"halo dunia\", 5))\n\
         cetak(potong(\"halo\", -2))\n\
         cetak(potong(\"héllo\", 1, 3))\n\
         cetak(potong([1, 2, 3, 4, 5], 1, 3))\n\
         cetak(potong([1, 2, 3, 4, 5], -2))\n\
         cetak(potong([], 0))\n",
    );
}

#[test]
fn paritas_pilih_dan_rentang() {
    urai(
        "pilih-rentang",
        "untuk i dalam rentang(3) { cetak(i) }\n\
         untuk j dalam rentang(2, 5) { cetak(j) }\n\
         untuk k dalam rentang(5, 0, -2) { cetak(k) }\n\
         pilih 2 {\n\
             kasus 1 { cetak(\"satu\") }\n\
             kasus 2, 3 { cetak(\"dua atau tiga\") }\n\
             selainnya { cetak(\"lain\") }\n\
         }\n\
         pilih \"b\" {\n\
             kasus \"a\" { cetak(\"A\") }\n\
             kasus \"b\" { cetak(\"B\") }\n\
         }\n",
    );
}

#[test]
fn paritas_fungsi_bersarang_dalam_perulangan() {
    urai(
        "bersarang",
        "fungsi jumlah_hingga(batas) {\n\
             variabel total = 0\n\
             untuk variabel i = 1; i <= batas; i = i + 1 {\n\
                 total = total + i\n\
             }\n\
             kembali total\n\
         }\n\
         untuk i dalam rentang(1, 4) {\n\
             cetak(i, jumlah_hingga(i))\n\
         }\n",
    );
}
