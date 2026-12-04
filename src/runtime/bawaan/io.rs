use std::io::Write;

pub fn tulis_stdout(teks: &str) -> Result<(), String> {
    let stdout = std::io::stdout();
    let mut kunci = stdout.lock();
    match writeln!(kunci, "{}", teks) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(0),
        Err(e) => Err(format!("Galat IO: gagal menulis ke stdout: {}", e)),
    }
}

pub(super) fn tulis_stdout_tanpa_baris(teks: &str) -> Result<(), String> {
    let stdout = std::io::stdout();
    let mut kunci = stdout.lock();
    match write!(kunci, "{}", teks) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(0),
        Err(e) => return Err(format!("Galat IO: gagal menulis ke stdout: {}", e)),
    }
    match kunci.flush() {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(0),
        Err(e) => Err(format!("Galat IO: gagal menulis prompt: {}", e)),
    }
}
