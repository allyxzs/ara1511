
use ara1511::{grafico::chart_svg, json, nucleo::{analyze, demo_result, parse_date}, web::PAGINA};
#[test]
fn demo_totals() {
    let r = demo_result();
    assert_eq!(r.get("pending_total").unwrap().as_num(), 1341.90);
    assert_eq!(r.get("overdue").unwrap().as_num(), 1.0);
    assert_eq!(r.get("received_total").unwrap().as_num(), 59.50);
}
#[test]
fn date_math() { assert_eq!(parse_date("2026-12-18").unwrap() - parse_date("2026-12-01").unwrap(), 17); }
#[test]
fn empty_rejected() { assert!(analyze(&json::parse("{\"items\":[]}").unwrap()).is_err()); }
#[test]
fn chart_deterministic() { assert_eq!(chart_svg(), chart_svg()); }
#[test]
fn i18n_three_languages() {
    let start = PAGINA.find("const I18N=").unwrap() + "const I18N=".len();
    let end = PAGINA.find(";let lang").unwrap();
    let d = json::parse(&PAGINA[start..end]).unwrap();
    let en = match d.get("en").unwrap() { json::Json::Obj(m) => m.clone(), _ => panic!() };
    for lang in ["pt", "es"] {
        let other = match d.get(lang).unwrap() { json::Json::Obj(m) => m.clone(), _ => panic!() };
        assert_eq!(en.keys().collect::<Vec<_>>(), other.keys().collect::<Vec<_>>());
    }
    assert!(PAGINA.contains("data-lang=\"pt\"") && PAGINA.contains("localStorage"));
}
#[test]
fn readmes_linked() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for o in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(t.contains(o), "{} missing {}", f, o);
        }
    }
}
