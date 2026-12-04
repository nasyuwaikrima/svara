use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

pub fn jalankan_server_http<F>(port: u16, mut tangani_request: F) -> Result<(), String>
where
    F: FnMut(String, String) -> Result<String, String>,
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
                if reader.read_line(&mut baris_pertama).is_ok() {
                    let bagian: Vec<&str> = baris_pertama.split_whitespace().collect();
                    let metode = bagian.first().unwrap_or(&"GET").to_string();
                    let jalur = bagian.get(1).unwrap_or(&"/").to_string();

                    let body_respons = tangani_request(metode, jalur)?;
                    let respons_http = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body_respons.len(),
                        body_respons
                    );
                    let _ = stream.write_all(respons_http.as_bytes());
                }
            }
            Err(e) => eprintln!("Galat koneksi masuk: {}", e),
        }
    }
    Ok(())
}
