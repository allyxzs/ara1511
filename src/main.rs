
use ara1511::{grafico::chart_svg, json, nucleo::{analyze, demo_result}, web::serve};
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" { i += 2; continue; }
        args.push(raw[i].clone()); i += 1;
    }
    match args.first().map(|s| s.as_str()) {
        None => println!("Usage: ara1511 demo | track <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]"),
        Some("--version") => println!("ara1511 1.0.0"),
        Some("serve") => { if let Err(e) = serve() { eprintln!("{}", e); std::process::exit(1); } }
        Some("grafico") => {
            if let Some(out) = args.get(1) { std::fs::write(out, chart_svg()).unwrap(); }
            else { print!("{}", chart_svg()); }
        }
        Some("demo") => println!("{}", demo_result().to_string_compact()),
        Some("track") => {
            let path = args.get(1).unwrap_or_else(|| { eprintln!("missing JSON file"); std::process::exit(2); });
            let text = std::fs::read_to_string(path).unwrap();
            match json::parse(&text).and_then(|v| analyze(&v)) {
                Ok(r) => println!("{}", r.to_string_compact()),
                Err(e) => { eprintln!("{}", e); std::process::exit(1); }
            }
        }
        Some(other) => { eprintln!("unknown command: {}", other); std::process::exit(2); }
    }
}
