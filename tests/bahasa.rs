use std::fs;
use std::process::{Command, Output};

fn jalankan(nama: &str, kode: &str) -> Output {
    let berkas = std::env::temp_dir().join(format!(
        "svara_uji_{}_{}.svr",
        std::process::id(),
        nama
    ));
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

#[test]
fn angka_negatif_didukung() {
    let hasil = jalankan(
        "negatif",
        "variabel x = -5\ncetak(x, 2 - -3, -(2 + 3))\n",
    );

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
    assert!(stderr.contains("Galat Sintaks di baris 3, kolom 16"));
    assert!(stderr.contains("cetak(\"besar\""));
    assert!(stderr.contains("^"));
}

#[test]
fn contoh_halo_berjalan() {
    let hasil = Command::new(env!("CARGO_BIN_EXE_svara"))
        .arg("halo.svr")
        .output()
        .expect("gagal menjalankan contoh halo.svr");

    assert!(hasil.status.success());
    assert!(teks(&hasil.stdout).contains("Faktorial dari 5 adalah 120"));
}
