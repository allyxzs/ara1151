
use std::io::{Read, Write};
use std::net::TcpListener;
use ara1151::nucleo;
use ara1151::web::PAGINA;
const PORTA: u16 = 11510;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara1151 1.0.0"),
        Some("demo") => println!("{}", nucleo::to_json(&nucleo::demo())),
        Some("assess") => {
            let path = args.get(2).map(|s| s.as_str()).unwrap_or("exemplo/guia.json");
            let txt = std::fs::read_to_string(path).unwrap_or_else(|_| "{}".into());
            println!("{}", nucleo::to_json(&nucleo::assess(nucleo::parse_areas(&txt))));
        }
        Some("grafico") => {
            let svg = nucleo::grafico();
            if let Some(p) = args.get(2) { std::fs::write(p, &svg).expect("write grafico"); } else { print!("{}", svg); }
        }
        Some("serve") => serve(),
        _ => println!("Usage: ara1151 [demo|assess <file>|grafico [file]|serve|--version]"),
    }
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("bind 127.0.0.1");
    println!("ARA 1151 at http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 16384];
            let read = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..read]).to_string();
            let (ctype, body) = if req.starts_with("GET /api/health") {
                ("application/json", "{\"ok\":true,\"agente\":\"ara1151\",\"porta\":11510}".to_string())
            } else if req.starts_with("GET /api/demo") {
                ("application/json", nucleo::to_json(&nucleo::demo()))
            } else if req.starts_with("POST /api/assess") {
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
                ("application/json", nucleo::to_json(&nucleo::assess(nucleo::parse_areas(body))))
            } else { ("text/html; charset=utf-8", PAGINA.to_string()) };
            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", ctype, body.len(), body);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
