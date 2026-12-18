
use crate::json::Json;
use std::collections::BTreeMap;
pub const REF: &str = "2026-12-18";
pub const DEMO: &str = r#"{"reference_date": "2026-12-18", "items": [{"id": "R-101", "store": "Loja Exemplo", "amount": 189.9, "requested": "2026-12-01", "expected_days": 10, "status": "pending"}, {"id": "R-102", "store": "Airline Example", "amount": 742.0, "requested": "2026-11-20", "expected_days": 30, "status": "pending"}, {"id": "R-103", "store": "Market Example", "amount": 59.5, "requested": "2026-12-10", "expected_days": 5, "status": "received"}, {"id": "R-104", "store": "Hotel Example", "amount": 410.0, "requested": "2026-12-15", "expected_days": 15, "status": "chargeback"}]}"#;

pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
pub fn parse_date(s: &str) -> Option<i64> {
    let p: Vec<i64> = s.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() == 3 { Some(days_from_civil(p[0], p[1], p[2])) } else { None }
}
fn obj(pairs: Vec<(&str, Json)>) -> Json {
    Json::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect::<BTreeMap<_, _>>())
}
fn s(v: &str) -> Json { Json::Str(v.to_string()) }
fn n(v: f64) -> Json { Json::Num(v) }

pub fn analyze(input: &Json) -> Result<Json, String> {
    let items = input.get("items").map(|v| v.as_arr()).unwrap_or(&[]);
    if items.is_empty() { return Err("input needs a non-empty items list".into()); }
    let ref_days = parse_date(REF).unwrap();
    let (mut pending_total, mut overdue, mut received_total) = (0.0f64, 0i64, 0.0f64);
    let mut rows: Vec<(i64, String)> = Vec::new();
    for it in items {
        let amount = it.get("amount").map(|v| v.as_num()).unwrap_or(0.0);
        let status = it.get("status").map(|v| v.as_str()).unwrap_or("pending");
        let requested = it.get("requested").map(|v| v.as_str()).unwrap_or("");
        let expected = it.get("expected_days").map(|v| v.as_num() as i64).unwrap_or(0);
        let due = parse_date(requested).ok_or_else(|| format!("bad requested date {}", requested))? + expected;
        let left = due - ref_days;
        let label = if status == "received" { received_total += amount; "received".to_string() }
            else { pending_total += amount;
                if left < 0 { overdue += 1; format!("OVERDUE by {} day(s)", -left) }
                else if left == 0 { "due today".to_string() }
                else { format!("{} day(s) left", left) } };
        rows.push((left, format!("{} · {} · {:.2} · requested {} · promised {}d · {} · {}",
            it.get("id").map(|v| v.as_str()).unwrap_or("?"),
            it.get("store").map(|v| v.as_str()).unwrap_or("?"),
            amount, requested, expected, status, label)));
    }
    rows.sort_by_key(|r| r.0);
    let pending_count = items.iter().filter(|it| it.get("status").map(|v| v.as_str()) != Some("received")).count();
    Ok(obj(vec![
        ("agente", s("ara1511")), ("reference_date", s(REF)),
        ("pending_total", n((pending_total * 100.0).round() / 100.0)),
        ("received_total", n((received_total * 100.0).round() / 100.0)),
        ("overdue", n(overdue as f64)),
        ("metrics", Json::Arr(vec![
            obj(vec![("label", s("pending total")), ("value", s(&format!("{:.2}", pending_total)))]),
            obj(vec![("label", s("overdue")), ("value", s(&overdue.to_string()))]),
            obj(vec![("label", s("received")), ("value", s(&format!("{:.2}", received_total)))]),
        ])),
        ("rows", Json::Arr(rows.into_iter().map(|r| s(&r.1)).collect())),
        ("notes", Json::Arr(vec![
            s("Escalate overdue items in writing and keep the protocol; chargeback windows are set by your card issuer."),
            s("General information only — not legal or financial advice; refund and chargeback rules vary by country and contract."),
        ])),
        ("chart", Json::Arr(vec![
            obj(vec![("label", s("pending")), ("value", n(pending_count as f64))]),
            obj(vec![("label", s("overdue")), ("value", n(overdue as f64))]),
            obj(vec![("label", s("received")), ("value", n((items.len() - pending_count) as f64))]),
        ])),
        ("input", input.clone()),
    ]))
}
pub fn demo_result() -> Json { analyze(&crate::json::parse(DEMO).unwrap()).unwrap() }
