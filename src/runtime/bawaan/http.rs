use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

/// Respons HTTP terstruktur yang bisa dikembalikan handler Svara.
#[derive(Debug, Clone)]
pub struct ResponsHttp {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl ResponsHttp {
    pub fn teks(body: impl Into<String>) -> Self {
        Self {
            status: 200,
            headers: Vec::new(),
            body: body.into(),
        }
    }
}

pub fn jalankan_server_http<F>(port: u16, mut tangani_request: F) -> Result<(), String>
where
    F: FnMut(String, String) -> Result<ResponsHttp, String>,
{
    let alamat = format!("0.0.0.0:{}", port);
    let listener =
        TcpListener::bind(&alamat).map_err(|e| format!("Gagal membuka port {}: {}", port, e))?;

    println!("⚡ Server Svara HTTP aktif di http://0.0.0.0:{}", port);

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut reader = BufReader::new(&stream);
                let mut baris_pertama = String::new();
                if reader.read_line(&mut baris_pertama).is_err() {
                    continue;
                }

                let bagian: Vec<&str> = baris_pertama.split_whitespace().collect();
                let metode = bagian.first().unwrap_or(&"GET").to_string();
                let jalur = bagian.get(1).unwrap_or(&"/").to_string();

                // Baca sisa header sampai baris kosong agar koneksi bersih.
                loop {
                    let mut baris = String::new();
                    match reader.read_line(&mut baris) {
                        Ok(0) => break,
                        Ok(_) if baris == "\r\n" || baris == "\n" => break,
                        Ok(_) => {}
                        Err(_) => break,
                    }
                }

                let respons = tangani_request(metode, jalur)?;
                let _ = stream.write_all(susun_respons(&respons).as_bytes());
            }
            Err(e) => eprintln!("Galat koneksi masuk: {}", e),
        }
    }
    Ok(())
}

/// Susun respons HTTP lengkap, termasuk header bawaan dan sanitasi nilai.
pub fn susun_respons(respons: &ResponsHttp) -> String {
    let mut baris = vec![format!(
        "HTTP/1.1 {} {}",
        respons.status,
        alasan_status(respons.status)
    )];
    let mut ada_tipe_konten = false;

    for (nama, nilai) in &respons.headers {
        let nama = nama.trim().replace(['\r', '\n'], "");
        let nilai = nilai.trim().replace(['\r', '\n'], "");
        if nama.is_empty() {
            continue;
        }
        if nama.eq_ignore_ascii_case("content-type") {
            ada_tipe_konten = true;
        }
        if nama.eq_ignore_ascii_case("content-length") || nama.eq_ignore_ascii_case("connection") {
            continue;
        }
        baris.push(format!("{}: {}", nama, nilai));
    }

    if !ada_tipe_konten {
        baris.push("Content-Type: text/plain; charset=utf-8".to_string());
    }
    baris.push(format!("Content-Length: {}", respons.body.len()));
    baris.push("Connection: close".to_string());

    format!("{}\r\n\r\n{}", baris.join("\r\n"), respons.body)
}

fn alasan_status(status: u16) -> &'static str {
    match status {
        100 => "Continue",
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        422 => "Unprocessable Entity",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        503 => "Service Unavailable",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respons_memakai_status_dan_header_kustom() {
        let respons = ResponsHttp {
            status: 201,
            headers: vec![
                ("Content-Type".to_string(), "application/json".to_string()),
                ("X-Uji".to_string(), "ya".to_string()),
            ],
            body: "{\"ok\":true}".to_string(),
        };
        let teks = susun_respons(&respons);

        assert!(teks.starts_with("HTTP/1.1 201 Created\r\n"));
        assert!(teks.contains("Content-Type: application/json\r\n"));
        assert!(teks.contains("X-Uji: ya\r\n"));
        assert!(teks.contains("Content-Length: 11\r\n"));
        assert!(teks.ends_with("\r\n\r\n{\"ok\":true}"));
    }

    #[test]
    fn respons_menambahkan_tipe_konten_bawaan() {
        let teks = susun_respons(&ResponsHttp::teks("halo"));
        assert!(teks.contains("Content-Type: text/plain; charset=utf-8\r\n"));
        assert!(teks.ends_with("\r\n\r\nhalo"));
    }
}
