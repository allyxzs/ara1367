use ara1367::grafico::chart_svg;
use ara1367::json::parse_records;
use ara1367::nucleo::{archive, demo_records, summary_json, Summary};
use ara1367::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let (title, tail) = match lang {
        "pt" => (
            "ARA 1367 — Arquivo de Festas Populares (demo fictícia, 2026-12-17)",
            "registros · completude média · risco médio · alto/crítico · grupos duplicados · maior risco",
        ),
        "es" => (
            "ARA 1367 — Archivo de Fiestas Populares (demo ficticia, 2026-12-17)",
            "registros · completitud media · riesgo medio · alto/crítico · grupos duplicados · mayor riesgo",
        ),
        _ => (
            "ARA 1367 — Popular Festivals Archive (fictional demo, 2026-12-17)",
            "records · mean completeness · mean risk · high/critical · duplicate groups · most at risk",
        ),
    };
    println!("{}", title);
    for a in &s.ranking {
        println!(
            "- {:<42} completeness {:>5.1}%  risk {:>3} {:<8} missing: {}",
            a.record.name,
            a.completeness,
            a.risk,
            a.level,
            if a.missing.is_empty() { "-".to_string() } else { a.missing.join(",") }
        );
    }
    println!(
        "{} {} | {:.1}% | {:.1} | {} | {} | {}",
        s.count, tail, s.mean_completeness, s.mean_risk, s.high_risk,
        s.duplicates.len(), s.most_at_risk
    );
    for c in &s.categories {
        println!("  category {:<14} n={} completeness {:.1}% risk {:.1}",
            c.category, c.count, c.mean_completeness, c.mean_risk);
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13670").expect("bind 127.0.0.1:13670");
    println!("ARA 1367 Popular Festivals Archive at http://127.0.0.1:13670");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1367\",\"porta\":13670}");
        } else if first.starts_with("GET /api/demo") {
            let s = archive(&demo_records()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/archive") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_records(body).and_then(|r| archive(&r)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1367::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1367 1.0.0"),
        "demo" => show(&archive(&demo_records()).unwrap(), lang),
        "archive" | "arquivo" => {
            let path = args.get(1).expect("usage: ara1367 archive exemplo/festas.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let records = parse_records(&raw).expect("parse records");
            show(&archive(&records).expect("archive"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_records())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | archive <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
