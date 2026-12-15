//! Uji bootstrap: kompilator Svara harus dapat mengompilasi dirinya sendiri
//! secara deterministik. Bukti utamanya adalah `gen2` dan `gen3` identik
//! secara byte.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Bootstrap {
    folder: PathBuf,
}

impl Bootstrap {
    fn baru(nama: &str) -> Self {
        let folder = std::env::temp_dir().join(format!(
            "svara-bootstrap-uji-{}-{}",
            std::process::id(),
            nama
        ));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("gagal membuat folder uji bootstrap");
        Self { folder }
    }

    fn jalankan(&self, program: &Path, argumen: &[&str]) -> std::process::Output {
        Command::new(program)
            .args(argumen)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap_or_else(|galat| panic!("gagal menjalankan {}: {galat}", program.display()))
    }

    fn kompilasi(&self, kompilator: &Path, sumber: &Path, keluaran: &Path) {
        let mut argumen = Vec::new();
        if kompilator == Path::new(env!("CARGO_BIN_EXE_svara")) {
            argumen.push("native");
        }
        argumen.push(sumber.to_str().expect("path sumber bukan UTF-8"));
        argumen.push("-o");
        argumen.push(keluaran.to_str().expect("path keluaran bukan UTF-8"));

        let hasil = self.jalankan(kompilator, &argumen);
        assert!(
            hasil.status.success(),
            "kompilasi dengan {} gagal: {}",
            kompilator.display(),
            String::from_utf8_lossy(&hasil.stderr)
        );
        assert!(
            keluaran.is_file(),
            "kompilasi dengan {} tidak menghasilkan {}",
            kompilator.display(),
            keluaran.display()
        );
    }
}

impl Drop for Bootstrap {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

#[test]
fn kompilator_native_dapat_membangun_dirinya_sendiri() {
    let akar = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sumber = akar.join("compiler_native/utama.svr");
    assert!(
        sumber.is_file(),
        "sumber kompilator native tidak ditemukan: {}",
        sumber.display()
    );

    let uji = Bootstrap::baru("diri-sendiri");
    let gen1 = uji.folder.join("svarac-gen1");
    let gen2 = uji.folder.join("svarac-gen2");
    let gen3 = uji.folder.join("svarac-gen3");

    // Seed Rust menghasilkan gen1, lalu gen1 menghasilkan gen2 dan gen2
    // menghasilkan gen3. Ketiganya membaca sumber yang sama.
    uji.kompilasi(Path::new(env!("CARGO_BIN_EXE_svara")), &sumber, &gen1);
    uji.kompilasi(&gen1, &sumber, &gen2);
    uji.kompilasi(&gen2, &sumber, &gen3);

    let isi_gen2 = fs::read(&gen2).expect("gagal membaca gen2");
    let isi_gen3 = fs::read(&gen3).expect("gagal membaca gen3");
    assert_eq!(
        isi_gen2, isi_gen3,
        "gen2 dan gen3 harus identik agar bootstrap deterministik"
    );

    // Biner hasil bootstrap harus tetap berperilaku benar pada program kecil.
    let program = uji.folder.join("program.svr");
    fs::write(
        &program,
        "fungsi utama() -> i64 {\n\
             variabel i: i64 = 0\n\
             variabel total: i64 = 0\n\
             selama i < 10 {\n\
                 i = i + 1\n\
                 jika i == 4 { lanjut }\n\
                 total = total + i\n\
             }\n\
             kembali total\n\
         }\n",
    )
    .expect("gagal menulis program uji");
    let biner = uji.folder.join("program");
    uji.kompilasi(&gen2, &program, &biner);

    let hasil = uji.jalankan(&biner, &[]);
    assert_eq!(
        hasil.status.code(),
        Some(51),
        "program hasil bootstrap memberi kode keluar yang salah"
    );
}
