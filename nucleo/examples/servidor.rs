//! Abre as mesmas telas num navegador, para testar sem montar o programa:
//! cargo run -p nucleo --example servidor -- <pasta dos dados> <porta> [celular]
use nucleo::{chamar, Mesa};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::{net::TcpListener, sync::{Arc, Mutex}};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui"); let porta = a.get(2).map_or("8770", |p| p.as_str());
    let m = Arc::new(Mutex::new(Mesa::abrir(a[1].as_ref(), a.get(3).is_some()).unwrap())); let l = TcpListener::bind(format!("127.0.0.1:{porta}")).unwrap(); println!("http://localhost:{porta}");
    { let m = m.clone(); std::thread::spawn(move || loop { std::thread::sleep(std::time::Duration::from_millis(250)); nucleo::trancar(&m).salvar_se_mudou(); }); }
    for c in l.incoming().flatten() {
        let (m, ui) = (m.clone(), ui.clone());
        std::thread::spawn(move || {
            let mut r = BufReader::new(&c); let mut l1 = String::new(); if r.read_line(&mut l1).is_err() { return; } let mut n = 0;
            loop { let mut l = String::new(); if r.read_line(&mut l).unwrap_or(0) <= 2 { break; } if let Some(v) = l.to_lowercase().strip_prefix("content-length:") { n = v.trim().parse().unwrap_or(0); } }
            let mut b = vec![0; n]; if r.read_exact(&mut b).is_err() { return; } let cam = l1.split(' ').nth(1).unwrap_or("/").split('?').next().unwrap().trim_start_matches('/').to_string();
            let (cod, tipo, corpo) = if let Some(nome) = cam.strip_prefix("api/") { match chamar(&m, nome, &serde_json::from_slice(&b).unwrap_or(Value::Null)) { Ok(v) => (200, "application/json", v.to_string().into_bytes()), Err(e) => (400, "application/json", Value::String(e).to_string().into_bytes()) } }
                else { let f = if cam.is_empty() { "index.html" } else { &cam }; match std::fs::read(if f == "tela.js" { ui.join("../testes/tela.js") } else { ui.join(f.replace("..", "")) }) { Ok(d) => (200, match f.rsplit('.').next() { Some("html") => "text/html", Some("css") => "text/css", Some("js") => "text/javascript", Some("jpg") => "image/jpeg", _ => "image/png" }, d), Err(_) => (404, "text/plain", vec![]) } };
            let _ = (&c).write_all(format!("HTTP/1.1 {cod} X\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", corpo.len()).as_bytes()).and_then(|_| (&c).write_all(&corpo));
        });
    }
}
