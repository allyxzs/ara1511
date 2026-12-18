
use crate::json;
use crate::nucleo::{analyze, demo_result};
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORT: u16 = 15110;
pub const PAGINA: &str = "<!doctype html>
<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">
<title>ARA 1511 — Refund Tracker</title><style>
:root{--accent:#4ade80;--bg:#0b0f17;--glass:rgba(255,255,255,.06);--text:#f4f7fb;--muted:#a7b3c4}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,Segoe UI,sans-serif;background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--accent) 32%,transparent),transparent),var(--bg);color:var(--text)}
.wrap{max-width:1080px;margin:0 auto;padding:24px 18px 48px}
.top{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:var(--glass);border:1px solid rgba(255,255,255,.14);border-radius:999px;padding:5px;backdrop-filter:blur(10px)}
.pill button{border:0;border-radius:999px;padding:7px 14px;background:transparent;color:var(--muted);cursor:pointer;font-weight:700}
.pill button[aria-pressed=true]{background:var(--accent);color:#10131a}
.hero{margin-top:18px;background:linear-gradient(145deg,rgba(255,255,255,.10),rgba(255,255,255,.03));border:1px solid rgba(255,255,255,.14);border-radius:28px;padding:30px;backdrop-filter:blur(14px)}
.hero h1{font-size:clamp(30px,5vw,52px);line-height:1.05;margin:8px 0}.hero p{color:var(--muted);max-width:680px;font-size:18px}
.kicker{color:var(--accent);font-weight:800;letter-spacing:.14em;text-transform:uppercase;font-size:12px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px;margin-top:18px}
.card{background:var(--glass);border:1px solid rgba(255,255,255,.13);border-radius:22px;padding:20px;backdrop-filter:blur(12px)}
.big{font-size:clamp(30px,4vw,44px);font-weight:850;color:var(--accent);overflow-wrap:anywhere}
.lbl{color:var(--muted);font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.panel{margin-top:18px;background:var(--glass);border:1px solid rgba(255,255,255,.13);border-radius:24px;padding:22px}
textarea{width:100%;min-height:170px;border-radius:16px;border:1px solid rgba(255,255,255,.18);background:#0d1320;color:var(--text);padding:14px;font-family:ui-monospace,Menlo,monospace}
.btn{border:0;border-radius:999px;padding:12px 20px;background:var(--accent);color:#10131a;font-weight:850;cursor:pointer;margin:12px 8px 0 0}
.btn.ghost{background:transparent;color:var(--text);border:1px solid rgba(255,255,255,.25)}
.rows{list-style:none;padding:0;margin:0}.rows li{padding:12px 4px;border-bottom:1px solid rgba(255,255,255,.08);overflow-wrap:anywhere}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#0d1320;border-radius:16px;padding:16px}
.warn{border-left:5px solid var(--accent);color:var(--muted);padding:6px 14px;margin-top:18px}
.hero{border-left:10px dotted var(--accent)}.rows li{border-left:6px dashed var(--accent)}
</style></head><body><main class=\"wrap\">
<div class=\"top\"><span class=\"kicker\">ARA 1511 · refund ticket rail</span>
<nav class=\"pill\" aria-label=\"Language\"><button data-lang=\"en\">EN</button><button data-lang=\"pt\">PT</button><button data-lang=\"es\">ES</button></nav></div>
<section class=\"hero\"><div class=\"kicker\" data-i18n=\"local\"></div><h1 data-i18n=\"title\"></h1><p data-i18n=\"subtitle\"></p></section>
<h2 data-i18n=\"metrics\"></h2><section class=\"grid\" id=\"metrics\"></section>
<section class=\"panel\"><h2 data-i18n=\"input\"></h2><textarea id=\"input\" spellcheck=\"false\"></textarea>
<button class=\"btn\" id=\"run\" data-i18n=\"run\"></button><button class=\"btn ghost\" id=\"demoBtn\" data-i18n=\"demo\"></button>
<p id=\"msg\" role=\"status\"></p></section>
<section class=\"panel\"><h2 data-i18n=\"details\"></h2><ul class=\"rows\" id=\"rows\"></ul>
<h3 data-i18n=\"notes\"></h3><ul class=\"rows\" id=\"notes\"></ul>
<h3 data-i18n=\"results\"></h3><pre id=\"out\"></pre></section>
<p class=\"warn\" data-i18n=\"disclaimer\"></p></main>
<script>
const I18N={\"en\": {\"title\": \"Refund Tracker\", \"subtitle\": \"Track refunds and chargebacks against their promised deadlines and see what is overdue first.\", \"demo\": \"Load demo\", \"run\": \"Run analysis\", \"input\": \"Your JSON input\", \"results\": \"Results\", \"metrics\": \"Key numbers\", \"details\": \"Details\", \"notes\": \"Notes\", \"disclaimer\": \"Honest limit: general information and organization only — not legal advice and no substitute for a lawyer, consumer-protection body, bank ombudsman or official authority. Rules and deadlines vary by country and contract; verify before acting.\", \"lang\": \"Language\", \"loading\": \"Loading demo…\", \"error\": \"Could not run. Check the JSON and try again.\", \"local\": \"Local & private · 127.0.0.1 only · no account, no cloud\"}, \"pt\": {\"title\": \"Rastreador de Reembolsos\", \"subtitle\": \"Acompanhe reembolsos e estornos contra os prazos prometidos e veja primeiro o que está vencido.\", \"demo\": \"Carregar demonstração\", \"run\": \"Executar análise\", \"input\": \"Seu JSON de entrada\", \"results\": \"Resultados\", \"metrics\": \"Números principais\", \"details\": \"Detalhes\", \"notes\": \"Observações\", \"disclaimer\": \"Limite honesto: apenas informação geral e organização — não é aconselhamento jurídico e não substitui advogado, órgão de defesa do consumidor, ouvidoria do banco ou autoridade oficial. Regras e prazos variam por país e contrato; verifique antes de agir.\", \"lang\": \"Idioma\", \"loading\": \"Carregando demonstração…\", \"error\": \"Não foi possível executar. Confira o JSON e tente de novo.\", \"local\": \"Local e privado · só 127.0.0.1 · sem conta, sem nuvem\"}, \"es\": {\"title\": \"Rastreador de Reembolsos\", \"subtitle\": \"Sigue reembolsos y contracargos frente a sus plazos prometidos y ve primero lo vencido.\", \"demo\": \"Cargar demostración\", \"run\": \"Ejecutar análisis\", \"input\": \"Tu JSON de entrada\", \"results\": \"Resultados\", \"metrics\": \"Cifras clave\", \"details\": \"Detalles\", \"notes\": \"Notas\", \"disclaimer\": \"Límite honesto: solo información general y organización — no es asesoramiento legal ni sustituye a un abogado, organismo de protección al consumidor, defensor del cliente bancario o autoridad oficial. Las reglas y plazos varían por país y contrato; verifica antes de actuar.\", \"lang\": \"Idioma\", \"loading\": \"Cargando demostración…\", \"error\": \"No se pudo ejecutar. Revisa el JSON e inténtalo de nuevo.\", \"local\": \"Local y privado · solo 127.0.0.1 · sin cuenta, sin nube\"}};let lang=localStorage.getItem(\"ara1511-lang\")||\"en\";if(!I18N[lang])lang=\"en\";
const $=id=>document.getElementById(id);
function apply(){document.documentElement.lang=lang===\"pt\"?\"pt-BR\":lang;document.querySelectorAll(\"[data-i18n]\").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
document.querySelectorAll(\"[data-lang]\").forEach(b=>b.setAttribute(\"aria-pressed\",b.dataset.lang===lang));}
document.querySelectorAll(\"[data-lang]\").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem(\"ara1511-lang\",lang);apply();});
function render(r){$(\"metrics\").innerHTML=(r.metrics||[]).map(m=>'<article class=\"card\"><div class=\"big\">'+m.value+'</div><div class=\"lbl\">'+m.label+'</div></article>').join(\"\");
$(\"rows\").innerHTML=(r.rows||[]).map(x=>\"<li>\"+x+\"</li>\").join(\"\");$(\"notes\").innerHTML=(r.notes||[]).map(x=>\"<li>\"+x+\"</li>\").join(\"\");
$(\"out\").textContent=r.letter||JSON.stringify(r,null,2);if(r.input)$(\"input\").value=JSON.stringify(r.input,null,2);}
async function demo(){$(\"msg\").textContent=I18N[lang].loading;try{const r=await(await fetch(\"/api/demo\")).json();render(r);$(\"msg\").textContent=\"\";}catch(e){$(\"msg\").textContent=I18N[lang].error;}}
$(\"demoBtn\").onclick=demo;
$(\"run\").onclick=async()=>{try{const body=$(\"input\").value;JSON.parse(body);const res=await fetch(\"/api/track\",{method:\"POST\",headers:{\"Content-Type\":\"application/json\"},body});if(!res.ok)throw 0;render(await res.json());$(\"msg\").textContent=\"\";}catch(e){$(\"msg\").textContent=I18N[lang].error;}};
apply();demo();
</script></body></html>
";
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1511 at http://127.0.0.1:{} (local only)", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { let _ = handle(&mut s); }
    }
    Ok(())
}
fn handle(s: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut data = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = s.read(&mut buf)?;
        if n == 0 { break; }
        data.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&data).to_string();
        if let Some(pos) = text.find("\r\n\r\n") {
            let head = &text[..pos];
            let want: usize = head.lines().find_map(|l| {
                let (k, v) = l.split_once(':')?;
                if k.trim().eq_ignore_ascii_case("content-length") { v.trim().parse().ok() } else { None }
            }).unwrap_or(0);
            if text.len() - (pos + 4) >= want { break; }
        }
    }
    let req = String::from_utf8_lossy(&data).to_string();
    let first = req.lines().next().unwrap_or("").to_string();
    let (code, ctype, body) = if first.starts_with("GET / ") {
        (200, "text/html; charset=utf-8", PAGINA.to_string())
    } else if first.starts_with("GET /api/health") {
        (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1511\",\"porta\":{}}}", PORT))
    } else if first.starts_with("GET /api/demo") {
        (200, "application/json", demo_result().to_string_compact())
    } else if first.starts_with("POST /api/track") {
        let payload = req.split("\r\n\r\n").nth(1).unwrap_or("");
        match json::parse(payload).and_then(|v| analyze(&v)) {
            Ok(r) => (200, "application/json", r.to_string_compact()),
            Err(e) => (400, "application/json", format!("{{\"error\":\"[e]\" }}").replace("[e]", &json::escape(&e))),
        }
    } else { (404, "application/json", "{\"error\":\"not found\"}".to_string()) };
    let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, body.len(), body);
    s.write_all(resp.as_bytes())
}
