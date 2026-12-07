use std::fs;
use std::io::{Read, Write};
use std::process::{Command, Output, Stdio};

fn jalankan(nama: &str, kode: &str) -> Output {
    let berkas =
        std::env::temp_dir().join(format!("svara_uji_{}_{}.svr", std::process::id(), nama));
    fs::write(&berkas, kode).expect("gagal menulis berkas uji");

    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg(&berkas)
        .output()
        .expect("gagal menjalankan biner svara");

    let _ = fs::remove_file(&berkas);
    hasil
}

fn teks(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

fn jalankan_dengan_argumen(nama: &str, kode: &str, argumen: &[&str]) -> Output {
    let berkas =
        std::env::temp_dir().join(format!("svara_uji_{}_{}.svr", std::process::id(), nama));
    fs::write(&berkas, kode).expect("gagal menulis berkas uji");

    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg(&berkas)
        .args(argumen)
        .output()
        .expect("gagal menjalankan biner svara");

    let _ = fs::remove_file(&berkas);
    hasil
}

fn jalankan_dengan_stdin(args: &[&str], masukan: &str) -> Output {
    let mut anak = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("gagal menjalankan biner svara");

    anak.stdin
        .as_mut()
        .expect("stdin anak tidak tersedia")
        .write_all(masukan.as_bytes())
        .expect("gagal menulis ke stdin anak");

    anak.wait_with_output()
        .expect("gagal menunggu proses svara")
}

#[test]
fn angka_negatif_didukung() {
    let hasil = jalankan("negatif", "variabel x = -5\ncetak(x, 2 - -3, -(2 + 3))\n");

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "-5 5 -5\n");
}

#[test]
fn variabel_di_dalam_blok_tidak_bocor() {
    let hasil = jalankan(
        "scope_bocor",
        "jika benar {\n  variabel bocor = 42\n}\ncetak(bocor)\n",
    );

    assert!(!hasil.status.success());
    assert!(teks(&hasil.stderr).contains("Variabel 'bocor' tidak ditemukan"));
}

#[test]
fn ubah_variabel_luar_dari_dalam_blok() {
    let hasil = jalankan(
        "scope_ubah",
        "variabel total = 0\njika benar {\n  total = 5\n}\ncetak(total)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "5\n");
}

#[test]
fn galat_leksikal_menampilkan_baris_kolom_dan_penanda() {
    let hasil = jalankan("galat_leksikal", "cetak(\"halo)\n");
    let stderr = teks(&hasil.stderr);

    assert!(!hasil.status.success());
    assert!(stderr.contains("Galat Leksikal di baris 1, kolom 7"));
    assert!(stderr.contains("cetak(\"halo)"));
    assert!(stderr.contains("^"));
}

#[test]
fn galat_sintaks_menampilkan_posisi() {
    let hasil = jalankan(
        "galat_sintaks",
        "variabel x = 10\njika x > 5 {\n  cetak(\"besar\"\n}\n",
    );
    let stderr = teks(&hasil.stderr);

    assert!(!hasil.status.success());
    assert!(stderr.contains("Galat Sintaks di baris 4, kolom 1"));
    assert!(stderr.contains("Diharapkan ')'"));
    assert!(stderr.contains("^"));
}

#[test]
fn operator_logika_dan_perbandingan() {
    let hasil = jalankan(
        "operator",
        "cetak(7 % 4, 7 >= 7, 6 <= 5, 2 != 3)\n\
         cetak(benar dan salah, benar atau salah, tidak salah)\n\
         cetak(kosong == kosong, kosong == 0)\n\
         cetak(tidak (1 > 2) && (3 >= 3) || salah)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "3 benar salah benar\nsalah benar benar\nbenar salah\nbenar\n"
    );
}

#[test]
fn penugasan_compound() {
    let hasil = jalankan(
        "compound",
        "variabel x = 7\nx += 3\ncetak(x)\nx *= 2\ncetak(x)\nx -= 4\ncetak(x)\nx /= 2\ncetak(x)\nx %= 4\ncetak(x)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "10\n20\n16\n8\n0\n");
}

#[test]
fn escape_teks_dan_komentar_blok() {
    let hasil = jalankan(
        "escape",
        "/* komentar\n   blok */\ncetak(\"baris1\\nbaris2\\t\\\"kutip\\\"\")\ncetak(1_000_000)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "baris1\nbaris2\t\"kutip\"\n1000000\n");
}

#[test]
fn untuk_c_style_dan_kontrol_alur() {
    let hasil = jalankan(
        "untuk",
        "variabel total = 0\n\
         untuk variabel i = 1; i <= 10; i += 1 {\n\
             jika i % 2 == 0 { lanjut }\n\
             total += i\n\
         }\n\
         cetak(total)\n\
         untuk variabel i = 1; i <= 10; i += 1 {\n\
             jika i == 4 { hentikan }\n\
             cetak(i)\n\
         }\n\
         untuk huruf dalam \"abc\" { cetak(huruf) }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "25\n1\n2\n3\na\nb\nc\n");
}

#[test]
fn selainnya_jika_berantai() {
    let hasil = jalankan(
        "selainnya_jika",
        "variabel skor = 75\n\
         jika skor >= 90 { cetak(\"A\") }\n\
         selainnya jika skor >= 70 { cetak(\"B\") }\n\
         selainnya { cetak(\"C\") }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "B\n");
}

#[test]
fn variabel_untuk_tidak_bocor_dan_hentikan_di_luar_loop_galat() {
    let bocor = jalankan(
        "untuk_bocor",
        "untuk variabel j = 0; j < 1; j += 1 { cetak(j) }\ncetak(j)\n",
    );
    assert!(!bocor.status.success());
    assert!(teks(&bocor.stderr).contains("Variabel 'j' tidak ditemukan"));

    let henti = jalankan("hentikan_luar", "hentikan\n");
    assert!(!henti.status.success());
    assert!(teks(&henti.stderr).contains("'hentikan' hanya boleh dipakai"));
}

#[test]
fn daftar_indeks_dan_operasi() {
    let hasil = jalankan(
        "daftar",
        "variabel a = [1, 2, 3]\n\
         a[0] = 10\n\
         a[-1] += 5\n\
         cetak(a, a[0], a[-1], panjang(a))\n\
         cetak([1, 2] == [1, 2], \"abc\"[1], [1] + [2])\n\
         cetak([1, [2, 3]][1][0])\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "[10, 2, 8] 10 8 3\nbenar b [1, 2]\n2\n"
    );
}

#[test]
fn kamus_kunci_dan_nilai() {
    let hasil = jalankan(
        "kamus",
        "variabel m = {b: 2, a: 1}\n\
         m[\"c\"] = 3\n\
         cetak(m)\n\
         cetak(m[\"a\"], m[\"x\"], kunci(m), nilai(m), panjang(m))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "{\"a\": 1, \"b\": 2, \"c\": 3}\n1 kosong [\"a\", \"b\", \"c\"] [1, 2, 3] 3\n"
    );
}

#[test]
fn akses_properti_titik_dan_komentar_pagar() {
    let hasil = jalankan(
        "titik",
        "# komentar pagar\n\
         variabel orang = { nama: \"Suyy\", umur: 20, alamat: { kota: \"Jakarta\" } }\n\
         cetak(orang.nama, orang.umur, orang.alamat.kota)\n\
         orang.umur += 1\n\
         orang.kota = \"Bandung\"\n\
         cetak(orang.umur, orang.kota)\n\
         cetak({ a: 1 }.a, 1.5 + 2.5)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "Suyy 20 Jakarta\n21 Bandung\n1 4\n");
}

#[test]
fn untuk_dalam_koleksi() {
    let hasil = jalankan(
        "untuk_koleksi",
        "variabel total = 0\n\
         untuk x dalam [1, 2, 3] { total += x }\n\
         cetak(total)\n\
         untuk k dalam {b: 2, a: 1} { cetak(k) }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "6\na\nb\n");
}

#[test]
fn fungsi_bawaan_koleksi_dan_teks() {
    let hasil = jalankan(
        "bawaan",
        "variabel x = []\n\
         dorong(x, 1)\n\
         dorong(x, 3)\n\
         sisip(x, 1, 2)\n\
         cetak(x, hapus(x, 1), x)\n\
         cetak(potong(\"halo dunia\", 0, 4), pisah(\"a,b\", \",\"), gabung([\"a\", \"b\"], \"-\"))\n\
         cetak(cari(\"halo\", \"lo\"), berisi(\"halo\", \"ha\"), huruf_besar(\"halo\"))\n\
         cetak(akar(9), pangkat(2, 10), mutlak(-5), min(3, 7), maks(3, 7))\n\
         cetak(tipe(1), tipe(\"a\"), tipe([]), tipe({}), ke_angka(\"3.5\"))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "[1, 3] 2 [1, 3]\nhalo [\"a\", \"b\"] a-b\n2 benar HALO\n3 1024 5 3 7\nangka teks daftar kamus 3.5\n"
    );
}

#[test]
fn untuk_dalam_dengan_indeks() {
    let hasil = jalankan(
        "untuk_indeks",
        "untuk i, buah dalam [\"apel\", \"jeruk\"] {\n\
             cetak(i, buah)\n\
         }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "0 apel\n1 jeruk\n");
}

#[test]
fn pilih_kasus_dan_selainnya() {
    let hasil = jalankan(
        "pilih",
        "untuk variabel i = 1; i <= 4; i += 1 {\n\
             pilih i {\n\
                 kasus 1 { cetak(\"satu\") }\n\
                 kasus 2, 3 { cetak(\"dua atau tiga\") }\n\
                 selainnya { cetak(\"lain\", i) }\n\
             }\n\
         }\n\
         pilih \"b\" {\n\
             kasus \"a\" { cetak(\"A\") }\n\
             kasus \"b\" { cetak(\"B\") }\n\
         }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "satu\ndua atau tiga\ndua atau tiga\nlain 4\nB\n"
    );
}

#[test]
fn alias_bila_dan_selama() {
    let hasil = jalankan(
        "alias",
        "variabel i = 0\n\
         selama i < 3 {\n\
             bila i == 1 { cetak(\"satu\") } selainnya { cetak(i) }\n\
             i += 1\n\
         }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "0\nsatu\n2\n");
}

#[test]
fn bantuan_koleksi_rentang_urut_dan_salin() {
    let hasil = jalankan(
        "bantuan_koleksi",
        "cetak(rentang(0, 5), rentang(5, 0, -2), rentang(0, 1, 0.5))\n\
         cetak(urutkan([3, 1, 2]), urutkan([\"b\", \"a\"]))\n\
         cetak(balik([1, 2, 3]), balik(\"abc\"))\n\
         cetak(jumlah([1, 2, 3]), rata_rata([1, 2, 3, 4]))\n\
         cetak(ada([1, 2], 2), ada({a: 1}, \"a\"), ada(\"halo\", \"al\"))\n\
         cetak(cari([10, 20], 20), cari(\"halo\", \"lo\"))\n\
         cetak(potong([1, 2, 3, 4], 1, 3), potong([1, 2, 3], -2))\n\
         variabel a = [[1, 2], {x: 3}]\n\
         variabel b = salin(a)\n\
         b[0][0] = 99\n\
         b[1].x = 100\n\
         cetak(a, b)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "[0, 1, 2, 3, 4] [5, 3, 1] [0, 0.5]\n\
         [1, 2, 3] [\"a\", \"b\"]\n\
         [3, 2, 1] cba\n\
         6 2.5\n\
         benar benar benar\n\
         1 2\n\
         [2, 3] [2, 3]\n\
         [[1, 2], {\"x\": 3}] [[99, 2], {\"x\": 100}]\n"
    );
}

#[test]
fn koleksi_bersiklus_tidak_membuat_crash() {
    let hasil = jalankan(
        "siklus",
        "variabel a = [1]\n\
         a[0] = a\n\
         cetak(panjang(ke_teks(a)) > 0)\n\
         coba {\n\
             salin(a)\n\
         } tangkap e {\n\
             cetak(berisi(e, \"siklus\"))\n\
         }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "benar\nbenar\n");
}

#[test]
fn indeks_di_luar_batas_galat() {
    let hasil = jalankan("indeks_galat", "cetak([1, 2][5])\n");

    assert!(!hasil.status.success());
    assert!(teks(&hasil.stderr).contains("di luar batas"));
}

#[test]
fn coba_tangkap_dan_lempar() {
    let hasil = jalankan(
        "coba",
        "coba {\n\
             cetak(\"sebelum\")\n\
             lempar \"ada masalah\"\n\
             cetak(\"tidak tercetak\")\n\
         } tangkap pesan {\n\
             cetak(\"tertangkap:\", pesan)\n\
         }\n\
         coba {\n\
             cetak([1][5])\n\
         } tangkap e {\n\
             cetak(\"indeks:\", e)\n\
         }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "sebelum\ntertangkap: ada masalah\nindeks: Galat Indeks: Indeks 5 di luar batas daftar (panjang 1)\n"
    );
}

#[test]
fn impor_berkas_modul_dan_impor_berulang() {
    let folder = std::env::temp_dir().join(format!("svara_modul_{}", std::process::id()));
    let sub = folder.join("sub");
    fs::create_dir_all(&sub).expect("gagal membuat folder modul uji");
    fs::write(
        sub.join("util.svr"),
        "fungsi dua_kali(x) { kembali x * 2 }\ncetak(\"util\")\n",
    )
    .expect("gagal menulis util.svr");
    fs::write(
        folder.join("math.svr"),
        "impor \"sub/util.svr\"\nfungsi empat_kali(x) { kembali dua_kali(dua_kali(x)) }\ncetak(\"math\")\n",
    )
    .expect("gagal menulis math.svr");
    fs::write(
        folder.join("main.svr"),
        "impor \"math.svr\"\nimpor \"math.svr\"\ncetak(empat_kali(3), dua_kali(5))\n",
    )
    .expect("gagal menulis main.svr");

    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg(folder.join("main.svr"))
        .output()
        .expect("gagal menjalankan modul uji");

    let _ = fs::remove_dir_all(&folder);
    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "util\nmath\n12 10\n");
}

#[test]
fn impor_berkas_tidak_ada_galat() {
    let hasil = jalankan("impor_hilang", "impor \"tidak_ada.svr\"\n");

    assert!(!hasil.status.success());
    assert!(teks(&hasil.stderr).contains("Galat Impor"));
}

#[test]
fn cli_versi_bantuan_dan_stdin() {
    let versi = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("--version")
        .output()
        .expect("gagal menjalankan --version");
    assert!(versi.status.success());
    assert!(teks(&versi.stdout).contains(&format!("Svara {}", env!("CARGO_PKG_VERSION"))));

    let bantuan = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("--help")
        .output()
        .expect("gagal menjalankan --help");
    assert!(bantuan.status.success());
    assert!(teks(&bantuan.stdout).contains("Penggunaan:"));

    let stdin = jalankan_dengan_stdin(&[], "cetak(\"dari stdin\", 1 + 2)\n");
    assert!(stdin.status.success());
    assert_eq!(teks(&stdin.stdout), "dari stdin 3\n");
}

#[test]
fn repl_menyimpan_state_dan_menampilkan_ekspresi() {
    let hasil = jalankan_dengan_stdin(
        &["repl"],
        "1 + 2\nvariabel x = 5\nx * 2\nfungsi kuadrat(n) {\n  kembali n * n\n}\nkuadrat(x)\n:keluar\n",
    );

    assert!(hasil.status.success());
    let stdout = teks(&hasil.stdout);
    assert!(stdout.contains("3"));
    assert!(stdout.contains("10"));
    assert!(stdout.contains("25"));
}

#[test]
fn operator_pangkat_dan_compound() {
    let hasil = jalankan(
        "pangkat",
        "cetak(2 ** 10, 2 ** 3 ** 2, -2 ** 2, 2 ** -1)\n\
         variabel x = 3\n\
         x **= 2\n\
         cetak(x)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "1024 512 -4 0.5\n9\n");
}

#[test]
fn ekspresi_kondisional_ternary() {
    let hasil = jalankan(
        "ternary",
        "cetak(benar ? \"ya\" : \"tidak\")\n\
         cetak(salah ? 1 : 2)\n\
         variabel n = 7\n\
         cetak(n % 2 == 0 ? \"genap\" : \"ganjil\")\n\
         cetak(benar ? salah ? 1 : 2 : 3)\n\
         cetak({ nilai: benar ? 10 : 20 })\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "ya\n2\nganjil\n2\n{\"nilai\": 10}\n");
}

#[test]
fn kondisi_ternary_harus_logika() {
    let hasil = jalankan("ternary_galat", "cetak(1 ? \"a\" : \"b\")\n");

    assert!(!hasil.status.success());
    assert!(teks(&hasil.stderr).contains("harus logika"));
}

#[test]
fn blok_akhirnya_selalu_dijalankan() {
    let hasil = jalankan(
        "akhirnya",
        "coba {\n\
             cetak(\"coba\")\n\
         } tangkap e {\n\
             cetak(\"tangkap\", e)\n\
         } akhirnya {\n\
             cetak(\"akhirnya-sukses\")\n\
         }\n\
         coba {\n\
             lempar \"boom\"\n\
         } tangkap e {\n\
             cetak(\"tangkap\", e)\n\
         } akhirnya {\n\
             cetak(\"akhirnya-gagal\")\n\
         }\n\
         coba {\n\
             cetak(\"coba-dua\")\n\
         } akhirnya {\n\
             cetak(\"akhirnya-dua\")\n\
         }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "coba\nakhirnya-sukses\ntangkap boom\nakhirnya-gagal\ncoba-dua\nakhirnya-dua\n"
    );
}

#[test]
fn coba_tanpa_tangkap_atau_akhirnya_galat_sintaks() {
    let hasil = jalankan("coba_kosong", "coba {\n  cetak(\"x\")\n}\n");

    assert!(!hasil.status.success());
    assert!(teks(&hasil.stderr).contains("harus diikuti"));
}

#[test]
fn parameter_dengan_nilai_bawaan() {
    let hasil = jalankan(
        "parameter_bawaan",
        "fungsi sapa(nama, salam = \"Halo\", tanda = \"!\") {\n\
             kembali salam + \", \" + nama + tanda\n\
         }\n\
         cetak(sapa(\"A\"))\n\
         cetak(sapa(\"A\", \"Hi\"))\n\
         cetak(sapa(\"A\", \"Hi\", \"?\"))\n\
         fungsi tambah(a, b = a + 1) { kembali a + b }\n\
         cetak(tambah(5), tambah(5, 10))\n\
         variabel f = fungsi(x, y = 2) { kembali x * y }\n\
         cetak(f(3), f(3, 4))\n\
         fungsi daftar(a, b, c = a + b, d = c + 1) { kembali [a, b, c, d] }\n\
         cetak(daftar(1, 2))\n\
         cetak(daftar(1, 2, 10))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "Halo, A!\nHi, A!\nHi, A?\n11 15\n6 12\n[1, 2, 3, 4]\n[1, 2, 10, 11]\n"
    );
}

#[test]
fn argumen_kurang_dari_parameter_wajib_galat() {
    let hasil = jalankan(
        "argumen_wajib",
        "fungsi f(a, b = 2) { kembali a + b }\ncetak(f())\n",
    );

    assert!(!hasil.status.success());
    assert!(teks(&hasil.stderr).contains("antara 1 dan 2"));
}

#[test]
fn utilitas_teks_tambahan() {
    let hasil = jalankan(
        "teks_tambahan",
        "cetak(kapital(\"halo dunia\"), judul(\"halo DUNIA svara\"))\n\
         cetak(ulangi(\"ab\", 3), hitung(\"aaa\", \"a\"), hitung(\"abc\", \"z\"))\n\
         cetak(ganti_sekali(\"a-b-c\", \"-\", \":\"))\n\
         cetak(\"[\" + pad_kiri(\"7\", 3) + \"]\", \"[\" + pad_kanan(\"7\", 3, \"0\") + \"]\")\n\
         cetak(\"[\" + potong_kiri(\"  halo  \") + \"]\", \"[\" + potong_kanan(\"  halo  \") + \"]\")\n\
         cetak(pecah_baris(\"a\\nb\\nc\"), kode_karakter(\"A\"), karakter(97))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "Halo dunia Halo Dunia Svara\nababab 3 0\na:b-c\n[  7] [700]\n[halo  ] [  halo]\n[\"a\", \"b\", \"c\"] 65 a\n"
    );
}

#[test]
fn utilitas_koleksi_tambahan() {
    let hasil = jalankan(
        "koleksi_tambahan",
        "cetak(pertama([1, 2, 3]), terakhir([1, 2, 3]), pertama([]))\n\
         cetak(maksimum([3, 9, 2]), minimum([3, 9, 2]))\n\
         cetak(unik([1, 2, 1, 3, 2]))\n\
         cetak(ratakan([1, [2, [3, 4]], 5]))\n\
         cetak(irisan([1, 2, 3], [2, 3, 4]), gabungan([1, 2], [2, 3]), selisih([1, 2, 3], [2]))\n\
         cetak(zip([1, 2], [\"a\", \"b\"]), enumerasi([\"x\", \"y\"]))\n\
         cetak(ambil([1, 2, 3], 2), buang([1, 2, 3], 2))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "1 3 kosong\n9 2\n[1, 2, 3]\n[1, 2, 3, 4, 5]\n[2, 3] [1, 2, 3] [1, 3]\n[[1, \"a\"], [2, \"b\"]] [[0, \"x\"], [1, \"y\"]]\n[1, 2] [3]\n"
    );
}

#[test]
fn pembantu_koleksi_tingkat_tinggi() {
    let hasil = jalankan(
        "koleksi_fungsi",
        "setiap([1, 2], fungsi(x) { cetak(\"item\", x) })\n\
         cetak(temukan([1, 2, 3], fungsi(x) { kembali x > 1 }))\n\
         cetak(temukan_indeks([1, 2, 3], fungsi(x) { kembali x > 1 }))\n\
         cetak(temukan([1, 2], fungsi(x) { kembali x > 9 }))\n\
         cetak(hitung_saring([1, 2, 3, 4], fungsi(x) { kembali x % 2 == 0 }))\n\
         cetak(ambil_selama([1, 2, 3, 1], fungsi(x) { kembali x < 3 }))\n\
         cetak(buang_selama([1, 2, 3, 1], fungsi(x) { kembali x < 3 }))\n\
         cetak(peta_datar([1, 2], fungsi(x) { kembali [x, x * x] }))\n\
         cetak(urutkan_dengan([{n: \"b\", u: 2}, {n: \"a\", u: 3}], fungsi(o) { kembali o.n }))\n\
         cetak(kelompokkan([1, 2, 3, 4], fungsi(x) { kembali x % 2 == 0 ? \"genap\" : \"ganjil\" }))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "item 1\nitem 2\n2\n1\nkosong\n2\n[1, 2]\n[3, 1]\n[1, 1, 2, 4]\n\
         [{\"n\": \"a\", \"u\": 3}, {\"n\": \"b\", \"u\": 2}]\n\
         {\"ganjil\": [1, 3], \"genap\": [2, 4]}\n"
    );
}

#[test]
fn utilitas_matematika_tambahan() {
    let hasil = jalankan(
        "matematika_tambahan",
        "cetak(pi() > 3.14, e() > 2.71)\n\
         cetak(log(e()), log(8, 2), log10(1000), eksp(0))\n\
         cetak(sin(0), cos(0), tan(0), atan2(1, 1) > 0.78)\n\
         cetak(faktorial(0), faktorial(5), gcd(12, 18), lcm(4, 6))\n\
         cetak(tanda(-5), tanda(0), tanda(3), batasi(15, 0, 10), pecahan(3.25))\n\
         cetak(ke_derajat(pi()), ke_radian(180) == pi())\n\
         cetak(acak_pilih([7]))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "benar benar\n1 3 3 1\n0 1 0 benar\n1 120 6 12\n-1 0 1 10 0.25\n180 benar\n7\n"
    );
}

#[test]
fn acak_pilih_daftar_kosong_galat() {
    let hasil = jalankan("acak_pilih_kosong", "cetak(acak_pilih([]))\n");

    assert!(!hasil.status.success());
    assert!(teks(&hasil.stderr).contains("tidak kosong"));
}

#[test]
fn json_urai_dan_tulis() {
    let hasil = jalankan(
        "json",
        "variabel j = json_urai(\"{\\\"nama\\\":\\\"Svara\\\",\\\"versi\\\":1,\\\"aktif\\\":true,\\\"daftar\\\":[1,2,null],\\\"nested\\\":{\\\"x\\\":1.5}}\")\n\
         cetak(j.nama, j.versi, j.aktif, j.daftar, j.nested.x)\n\
         cetak(json_tulis({b: 2, a: [1, \"x\", benar, kosong]}))\n\
         cetak(json_tulis_indah({a: 1, b: [2, 3]}))\n\
         cetak(json_urai(\"[1, 2, 3]\"), json_urai(\"\\\"halo\\\\u0021\\\"\"))\n\
         cetak(json_tulis(json_urai(\"{\\\"angka\\\":-1.25e2}\")))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "Svara 1 benar [1, 2, kosong] 1.5\n\
         {\"a\":[1,\"x\",true,null],\"b\":2}\n\
         {\n  \"a\": 1,\n  \"b\": [\n    2,\n    3\n  ]\n}\n\
         [1, 2, 3] halo!\n\
         {\"angka\":-125}\n"
    );
}

#[test]
fn json_tidak_valid_galat() {
    let hasil = jalankan("json_galat", "cetak(json_urai(\"{a: 1}\"))\n");

    assert!(!hasil.status.success());
    assert!(teks(&hasil.stderr).contains("Galat JSON"));
}

#[test]
fn argumen_cli_dan_lingkungan_sistem() {
    let berkas = std::env::temp_dir().join(format!("svara_uji_{}_sistem.svr", std::process::id()));
    fs::write(
        &berkas,
        "cetak(argumen())\n\
         cetak(lingkungan_ambil(\"SVARA_UJI\"), lingkungan_ambil(\"TIDAK_ADA\", \"bawaan\"))\n\
         cetak(panjang(nama_os()) > 0, panjang(arsitektur()) > 0, tidur(1))\n",
    )
    .expect("gagal menulis berkas uji sistem");

    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg(&berkas)
        .args(["satu", "dua"])
        .env("SVARA_UJI", "aktif")
        .output()
        .expect("gagal menjalankan uji sistem");

    let _ = fs::remove_file(&berkas);
    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "[\"satu\", \"dua\"]\naktif bawaan\nbenar benar kosong\n"
    );
}

#[test]
fn argumen_dipisahkan_oleh_pemisah_ganda() {
    let hasil = jalankan_dengan_argumen(
        "argumen_pemisah",
        "cetak(argumen())\n",
        &["--", "-x", "nilai"],
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "[\"-x\", \"nilai\"]\n");
}

#[test]
fn cli_eval_check_dan_run() {
    let eval = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args(["eval", "cetak(1 + 2)"])
        .output()
        .expect("gagal menjalankan svara eval");
    assert!(eval.status.success());
    assert_eq!(teks(&eval.stdout), "3\n");

    let folder = std::env::temp_dir().join(format!("svara_cli_{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("gagal membuat folder uji CLI");
    let berkas = folder.join("program.svr");
    fs::write(&berkas, "cetak(\"halo\", argumen())\n").expect("gagal menulis program.svr");

    let run = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("run")
        .arg(&berkas)
        .args(["a", "b"])
        .output()
        .expect("gagal menjalankan svara run");
    assert!(run.status.success());
    assert_eq!(teks(&run.stdout), "halo [\"a\", \"b\"]\n");

    let check = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args(["check", berkas.to_str().expect("folder bukan UTF-8")])
        .output()
        .expect("gagal menjalankan svara check");
    assert!(check.status.success());
    assert!(teks(&check.stdout).contains("OK:"));

    fs::write(&berkas, "jika benar {\n").expect("gagal menulis berkas rusak");
    let rusak = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args(["check", berkas.to_str().expect("folder bukan UTF-8")])
        .output()
        .expect("gagal menjalankan svara check rusak");
    assert!(!rusak.status.success());
    assert!(teks(&rusak.stderr).contains("Galat Sintaks"));

    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn format_template_posisional_dan_bernama() {
    let hasil = jalankan(
        "format",
        "cetak(format(\"Halo {}, umur {}\", \"A\", 20))\n\
         cetak(format(\"{1}-{0}-{0}\", \"a\", \"b\"))\n\
         cetak(format(\"{nama} ({umur})\", {nama: \"Svara\", umur: 3}))\n\
         cetak(format(\"{{literal}} {}\", benar))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "Halo A, umur 20\nb-a-a\nSvara (3)\n{literal} benar\n"
    );
}

#[test]
fn format_placeholder_tanpa_nilai_galat() {
    let hasil = jalankan("format_galat", "cetak(format(\"Halo {}\"))\n");

    assert!(!hasil.status.success());
    assert!(teks(&hasil.stderr).contains("Galat Format"));
}

#[test]
fn modul_berkas_info_salin_pindah_dan_folder() {
    let folder = std::env::temp_dir().join(format!("svara_berkas_{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    let kode = format!(
        "impor \"svara:berkas\"\n\
         variabel f = \"{}\"\n\
         variabel b = berkas_gabung(f, \"data.txt\")\n\
         cetak(berkas_buat_folder(f))\n\
         cetak(berkas_tulis(b, \"halo\"))\n\
         variabel info = berkas_info(b)\n\
         cetak(info.ada, info.jenis, info.ukuran, info.nama, info.ekstensi)\n\
         cetak(berkas_folder(b) == f)\n\
         berkas_salin(b, berkas_gabung(f, \"salin.txt\"))\n\
         cetak(berkas_baca(berkas_gabung(f, \"salin.txt\")))\n\
         berkas_pindah(berkas_gabung(f, \"salin.txt\"), berkas_gabung(f, \"pindah.txt\"))\n\
         cetak(berkas_ada(berkas_gabung(f, \"pindah.txt\")))\n\
         cetak(berkas_hapus_pohon(f))\n",
        folder.display()
    );

    let hasil = jalankan("berkas_lengkap", &kode);
    let _ = fs::remove_dir_all(&folder);

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "benar\nbenar\nbenar berkas 4 data.txt txt\nbenar\nhalo\nbenar\nbenar\n"
    );
}

#[test]
fn server_http_mengembalikan_status_dan_header() {
    let pendengar = std::net::TcpListener::bind("127.0.0.1:0").expect("gagal memilih port");
    let port = pendengar.local_addr().expect("gagal membaca port").port();
    drop(pendengar);

    let folder = std::env::temp_dir().join(format!("svara_http_{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("gagal membuat folder uji HTTP");
    let berkas = folder.join("server.svr");
    fs::write(
        &berkas,
        format!(
            "impor \"svara:http\"\n\
             fungsi handler(metode, jalur) {{\n\
                 jika jalur == \"/json\" {{\n\
                     kembali {{status: 201, headers: {{ \"Content-Type\": \"application/json\" }}, body: \"{{\\\"ok\\\":true}}\"}}\n\
                 }}\n\
                 kembali \"halo \" + jalur\n\
             }}\n\
             http_server({}, \"handler\")\n",
            port
        ),
    )
    .expect("gagal menulis server.svr");

    let mut anak = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg(&berkas)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("gagal menjalankan server HTTP");

    let mut koneksi = None;
    for _ in 0..100 {
        if let Ok(stream) = std::net::TcpStream::connect(("127.0.0.1", port)) {
            koneksi = Some(stream);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    let mut koneksi = koneksi.expect("server HTTP tidak menerima koneksi");
    koneksi
        .write_all(b"GET /json HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .expect("gagal mengirim permintaan HTTP");
    let mut respons = String::new();
    let _ = koneksi.read_to_string(&mut respons);

    let _ = anak.kill();
    let _ = anak.wait();
    let _ = fs::remove_dir_all(&folder);

    assert!(respons.starts_with("HTTP/1.1 201 Created"));
    assert!(respons.contains("Content-Type: application/json"));
    assert!(respons.ends_with("{\"ok\":true}"));
}

#[test]
fn cli_uji_menemukan_banyak_berkas_dalam_folder() {
    let folder = std::env::temp_dir().join(format!("svara_uji_folder_{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    let sub = folder.join("tests");
    fs::create_dir_all(sub.join("dalam")).expect("gagal membuat folder uji");

    fs::write(
        sub.join("satu.svr"),
        "uji \"satu\" { tegaskan(1 + 1 == 2, \"salah\") }\n",
    )
    .expect("gagal menulis satu.svr");
    fs::write(
        sub.join("dalam/dua.svr"),
        "uji \"dua\" { tegaskan(\"a\" == \"a\", \"salah\") }\n",
    )
    .expect("gagal menulis dua.svr");

    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args(["uji", sub.to_str().expect("folder bukan UTF-8")])
        .output()
        .expect("gagal menjalankan svara uji folder");

    let _ = fs::remove_dir_all(&folder);
    assert!(hasil.status.success());
    let stdout = teks(&hasil.stdout);
    assert!(stdout.contains("Menguji"));
    assert!(stdout.contains("Total: 2 lulus, 0 gagal dari 2 berkas"));
}

#[test]
fn rentang_satu_argumen() {
    let hasil = jalankan(
        "rentang_satu",
        "cetak(rentang(5), rentang(0, 3), rentang(0, 3, 2))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "[0, 1, 2, 3, 4] [0, 1, 2] [0, 2]\n");
}

#[test]
fn operasi_kamus_hapus_ambil_dan_gabung() {
    let hasil = jalankan(
        "kamus_operasi",
        "variabel m = {a: 1, b: 2}\n\
         cetak(ambil_kunci(m, \"a\"), ambil_kunci(m, \"x\"), ambil_kunci(m, \"x\", 99))\n\
         cetak(hapus_kunci(m, \"b\"), m)\n\
         cetak(gabung_kamus({a: 1, b: 2}, {b: 3, c: 4}))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "1 kosong 99\n2 {\"a\": 1}\n{\"a\": 1, \"b\": 3, \"c\": 4}\n"
    );
}

#[test]
fn encoding_base64_dan_hex() {
    let hasil = jalankan(
        "encoding",
        "cetak(base64_encode(\"Svara\"), base64_decode(\"U3ZhcmE=\"))\n\
         cetak(hex_encode(\"Svara\"), hex_decode(\"5376617261\"))\n\
         cetak(base64_encode(\"ñ☃\") == \"w7HimIM=\", base64_decode(base64_encode(\"halo dunia!\")))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "U3ZhcmE= Svara\n5376617261 Svara\nbenar halo dunia!\n"
    );
}

#[test]
fn assertion_tambahan_tegaskan_sama_dan_isi() {
    let hasil = jalankan(
        "assert_tambahan",
        "tegaskan_sama(1 + 1, 2)\n\
         tegaskan_isi([1])\n\
         tegaskan_isi(\"x\")\n\
         coba { tegaskan_sama(\"a\", \"b\") } tangkap e { cetak(e) }\n\
         coba { tegaskan_sama(1, 2, \"pesan khusus\") } tangkap e { cetak(e) }\n\
         coba { tegaskan_isi([]) } tangkap e { cetak(e) }\n\
         coba { tegaskan_isi(kosong, \"harus ada\") } tangkap e { cetak(e) }\n\
         cetak(\"selesai\")\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "Nilai tidak sama: '\"a\"' != '\"b\"'\n\
         pesan khusus\n\
         Nilai kosong padahal seharusnya berisi\n\
         harus ada\n\
         selesai\n"
    );
}

#[test]
fn literal_dan_panggilan_bisa_multi_baris() {
    let hasil = jalankan(
        "multibaris",
        "variabel a = [\n  1,\n  2,\n]\n\
         variabel b = {\n  x: 1,\n  y: 2,\n}\n\
         fungsi tambah(p, q) { kembali p + q }\n\
         cetak(a, b)\n\
         cetak(tambah(\n  1,\n  2,\n))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "[1, 2] {\"x\": 1, \"y\": 2}\n3\n");
}

#[test]
fn operator_gabung_kosong() {
    let hasil = jalankan(
        "gabung_kosong",
        "variabel a = kosong ?? \"bawaan\"\n\
         cetak(a)\n\
         cetak(0 ?? 5, salah ?? 7)\n\
         variabel k = {x: 1}\n\
         cetak(k.y ?? \"tidak ada\", k.x ?? 2)\n\
         cetak(kosong ?? kosong ?? 3)\n\
         fungsi efek() {\n\
             cetak(\"dipanggil\")\n\
             kembali 9\n\
         }\n\
         cetak(1 ?? efek())\n\
         cetak(kosong ?? efek())\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "bawaan\n0 salah\ntidak ada 1\n3\n1\ndipanggil\n9\n"
    );
}

#[test]
fn encoding_url() {
    let hasil = jalankan(
        "encoding_url",
        "cetak(url_encode(\"halo dunia!\"), url_decode(\"halo+dunia%21\"))\n\
         cetak(url_encode(\"a&b=c\"), url_decode(url_encode(\"ñ☃\")))\n\
         coba { url_decode(\"%zz\") } tangkap e { cetak(e) }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "halo%20dunia%21 halo dunia!\n\
         a%26b%3Dc ñ☃\n\
         Galat Kode: escape URL '%zz' tidak valid\n"
    );
}

#[test]
fn utilitas_koleksi_partisi_frekuensi_indeks_dan_putar() {
    let hasil = jalankan(
        "koleksi_partisi",
        "cetak(partisi([1, 2, 3, 4, 5], 2))\n\
         cetak(partisi([], 3), partisi([1, 2], 5))\n\
         cetak(frekuensi([\"a\", \"b\", \"a\", 1, 1, 1]))\n\
         cetak(indeks_semua([1, 2, 1, 3, 1], 1), indeks_semua([1], 9))\n\
         cetak(putar([1, 2, 3, 4], 1), putar([1, 2, 3, 4], -1), putar([], 2))\n\
         coba { partisi([1], 0) } tangkap e { cetak(e) }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "[[1, 2], [3, 4], [5]]\n\
         [] [[1, 2]]\n\
         {\"1\": 3, \"a\": 2, \"b\": 1}\n\
         [0, 2, 4] []\n\
         [2, 3, 4, 1] [4, 1, 2, 3] []\n\
         Galat Argumen: 'partisi' membutuhkan ukuran potongan positif\n"
    );
}

#[test]
fn tanggal_utc_dan_waktu_mili() {
    let hasil = jalankan(
        "tanggal_utc",
        "variabel t = tanggal_utc(951827696)\n\
         cetak(t.tahun, t.bulan, t.hari, t.jam, t.menit, t.detik)\n\
         cetak(t.hari_minggu, t.hari_tahun, t.zona, t.teks)\n\
         cetak(tanggal_utc(0).teks, tanggal_utc(1735689599).teks)\n\
         cetak(waktu_mili() > 1_600_000_000_000)\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "2000 2 29 12 34 56\n\
         Selasa 60 UTC 2000-02-29T12:34:56Z\n\
         1970-01-01T00:00:00Z 2024-12-31T23:59:59Z\n\
         benar\n"
    );
}

#[test]
fn pencocokan_pola_glob() {
    let hasil = jalankan(
        "cocok_pola",
        "cetak(cocok(\"halo.txt\", \"*.txt\"), cocok(\"halo.txt\", \"*.svr\"))\n\
         cetak(cocok(\"foto.png\", \"f?to.*\"), cocok(\"foto.png\", \"f?to\"))\n\
         cetak(cocok(\"abc\", \"a*c\"), cocok(\"abc\", \"a**c\"), cocok(\"\", \"*\"))\n\
         cetak(cocok(\"Svara\", \"svara\"), cocok(\"Svara\", \"S*\"))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "benar salah\nbenar salah\nbenar benar benar\nsalah benar\n"
    );
}

#[test]
fn entri_dan_dari_entri_kamus() {
    let hasil = jalankan(
        "entri_kamus",
        "variabel m = {b: 2, a: 1, c: [3]}\n\
         cetak(entri(m))\n\
         cetak(dari_entri([[\"x\", 10], [\"y\", 20]]))\n\
         cetak(dari_entri(entri(m)) == m)\n\
         coba { dari_entri([[\"x\"]]) } tangkap e { cetak(e) }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "[[\"a\", 1], [\"b\", 2], [\"c\", [3]]]\n\
         {\"x\": 10, \"y\": 20}\n\
         benar\n\
         Galat Argumen: setiap entri 'dari_entri' harus berisi 2 item\n"
    );
}

#[test]
fn format_lebar_perataan_dan_presisi() {
    let hasil = jalankan(
        "format_spesifikasi",
        "cetak(format(\"|{:.2}|{:.0}|\", 3.14159, 2.6))\n\
         cetak(format(\"|{:>8}|{:<8}|{:*^9}|\", \"abc\", \"abc\", \"abc\"))\n\
         cetak(format(\"|{:6}|{:6}|\", 42, \"ab\"))\n\
         cetak(format(\"{0:>4}-{1:<4}\", \"a\", \"b\"))\n\
         cetak(format(\"{nama:^7}\", {nama: \"Svara\"}))\n\
         coba { format(\"{:x}\", 1) } tangkap e { cetak(e) }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "|3.14|3|\n\
         |     abc|abc     |***abc***|\n\
         |    42|ab    |\n\
         \x20  a-b   \n\
         \x20Svara \n\
         Galat Format: lebar 'x' bukan angka valid\n"
    );
}

#[test]
fn peta_dan_saring_kamus() {
    let hasil = jalankan(
        "peta_kamus",
        "variabel m = {a: 1, b: 2, c: 3}\n\
         cetak(peta_kamus(m, fungsi(k, v) { kembali v * 10 }))\n\
         cetak(saring_kamus(m, fungsi(k, v) { kembali v % 2 == 1 }))\n\
         cetak(peta_kamus({}, fungsi(k, v) { kembali v }))\n\
         coba { peta_kamus([1], fungsi(k, v) { kembali v }) } tangkap e { cetak(e) }\n\
         coba { saring_kamus(m, fungsi(k, v) { kembali 1 }) } tangkap e { cetak(e) }\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "{\"a\": 10, \"b\": 20, \"c\": 30}\n\
         {\"a\": 1, \"c\": 3}\n\
         {}\n\
         Galat Tipe: 'peta_kamus' membutuhkan kamus, bukan 'daftar'\n\
         Galat Tipe: fungsi 'saring_kamus' harus mengembalikan logika, bukan 'angka'\n"
    );
}

#[test]
fn contoh_fitur_baru_berjalan() {
    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("examples/fitur_baru.svr")
        .output()
        .expect("gagal menjalankan contoh fitur_baru.svr");

    assert!(hasil.status.success());
    let keluaran = teks(&hasil.stdout);
    assert!(keluaran.contains("2 ** 10 = 1024"));
    assert!(keluaran.contains("url: halo%20dunia%20%26%20Svara"));
    assert!(keluaran.contains("sedang biru"));
    assert!(keluaran.contains("Sekarang: "));
}

#[test]
fn contoh_json_berjalan() {
    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("examples/json.svr")
        .output()
        .expect("gagal menjalankan contoh json.svr");

    assert!(hasil.status.success());
    assert!(teks(&hasil.stdout).contains("dibaca ulang: Ani"));
}

#[test]
fn contoh_halo_berjalan() {
    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("examples/halo.svr")
        .output()
        .expect("gagal menjalankan contoh halo.svr");

    assert!(hasil.status.success());
    assert!(teks(&hasil.stdout).contains("Faktorial dari 5 adalah 120"));
}

#[test]
fn closure_fungsi_anonim_dan_operasi_tingkat_tinggi() {
    let hasil = jalankan(
        "closure",
        "fungsi buat_penghitung() {\n\
             variabel n = 0\n\
             kembali fungsi() {\n\
                 n += 1\n\
                 kembali n\n\
             }\n\
         }\n\
         variabel c = buat_penghitung()\n\
         cetak(c())\n\
         cetak(c())\n\
         variabel d = buat_penghitung()\n\
         cetak(d())\n\
         cetak(peta([1, 2, 3], fungsi(x) { kembali x * 2 }))\n\
         cetak(saring([1, 2, 3, 4], fungsi(x) { kembali x % 2 == 0 }))\n\
         cetak(lipat([1, 2, 3], 0, fungsi(a, b) { kembali a + b }))\n\
         fungsi dua_kali(f, x) { kembali f(f(x)) }\n\
         cetak(dua_kali(fungsi(x) { kembali x + 1 }, 5))\n\
         cetak(panggil(fungsi(a, b) { kembali a * b }, 6, 7))\n\
         cetak(tipe(c))\n",
    );

    assert!(hasil.status.success());
    assert_eq!(
        teks(&hasil.stdout),
        "1\n2\n1\n[2, 4, 6]\n[2, 4]\n6\n7\n42\nfungsi\n"
    );
}

#[test]
fn blok_uji_dilewati_saat_program_biasa() {
    let hasil = jalankan(
        "uji_normal",
        "cetak(\"mulai\")\n\
         uji \"tidak dijalankan\" {\n\
             tegaskan(salah, \"blok uji tidak boleh jalan di mode biasa\")\n\
         }\n\
         cetak(\"selesai\")\n",
    );

    assert!(hasil.status.success());
    assert_eq!(teks(&hasil.stdout), "mulai\nselesai\n");
}

#[test]
fn cli_uji_melaporkan_lulus_dan_gagal() {
    let folder = std::env::temp_dir().join(format!("svara_uji_cli_{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("gagal membuat folder uji CLI");

    fs::write(
        folder.join("uji.svr"),
        "uji \"benar\" { tegaskan(1 + 1 == 2, \"salah\") }\n",
    )
    .expect("gagal menulis uji.svr");

    let lulus = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("uji")
        .current_dir(&folder)
        .output()
        .expect("gagal menjalankan svara uji");
    assert!(lulus.status.success());
    assert!(teks(&lulus.stdout).contains("1 lulus, 0 gagal"));

    fs::write(
        folder.join("gagal.svr"),
        "uji \"salah\" { tegaskan(1 == 2, \"satu bukan dua\") }\n",
    )
    .expect("gagal menulis gagal.svr");

    let gagal = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args(["uji", "gagal.svr"])
        .current_dir(&folder)
        .output()
        .expect("gagal menjalankan svara uji gagal");
    assert!(!gagal.status.success());
    assert!(teks(&gagal.stdout).contains("satu bukan dua"));
    assert!(teks(&gagal.stdout).contains("0 lulus, 1 gagal"));

    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn cli_init_membuat_proyek_yang_langsung_jalan() {
    let folder = std::env::temp_dir().join(format!("svara_init_{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);

    let init = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args(["init", folder.to_str().expect("folder bukan UTF-8")])
        .output()
        .expect("gagal menjalankan svara init");
    assert!(init.status.success());
    assert!(folder.join("modul.svr").exists());
    assert!(folder.join("utama.svr").exists());
    assert!(folder.join("uji.svr").exists());

    let jalan = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("utama.svr")
        .current_dir(&folder)
        .output()
        .expect("gagal menjalankan proyek hasil init");
    assert!(jalan.status.success());
    assert_eq!(teks(&jalan.stdout), "Halo, dunia!\n");

    let uji = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("uji")
        .current_dir(&folder)
        .output()
        .expect("gagal menjalankan uji proyek hasil init");
    assert!(uji.status.success());
    assert!(teks(&uji.stdout).contains("1 lulus, 0 gagal"));

    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn cli_install_menyalin_biner() {
    let folder = std::env::temp_dir().join(format!("svara_instal_{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);

    let install = Command::new(env!("CARGO_BIN_EXE_svara"))
        .args([
            "install",
            "--dir",
            folder.to_str().expect("folder bukan UTF-8"),
        ])
        .output()
        .expect("gagal menjalankan svara install");
    assert!(install.status.success());
    assert!(teks(&install.stdout).contains("terpasang di"));

    let tujuan = folder.join(if cfg!(windows) { "svara.exe" } else { "svara" });
    assert!(tujuan.is_file());

    let versi = Command::new(&tujuan)
        .arg("--version")
        .output()
        .expect("gagal menjalankan biner hasil install");
    assert!(versi.status.success());
    assert!(teks(&versi.stdout).contains(&format!("Svara {}", env!("CARGO_PKG_VERSION"))));

    let _ = fs::remove_dir_all(&folder);
}
