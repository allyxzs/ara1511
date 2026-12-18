
use crate::json::Json;
use crate::nucleo::demo_result;
pub fn chart_svg() -> String {
    let r = demo_result();
    let chart = r.get("chart").map(|v| v.as_arr()).unwrap_or(&[]);
    let mx = chart.iter().map(|c| c.get("value").map(|v| v.as_num()).unwrap_or(0.0)).fold(1.0f64, f64::max);
    let h = 90 + chart.len() * 54;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 820 {}\"><rect width=\"820\" height=\"{}\" rx=\"24\" fill=\"#0b0f17\"/><text x=\"24\" y=\"42\" font-family=\"sans-serif\" font-size=\"22\" font-weight=\"bold\" fill=\"#f4f7fb\">ARA 1511 — Refund Tracker</text>", h, h);
    for (i, c) in chart.iter().enumerate() {
        let y = 70 + i * 54;
        let v = c.get("value").map(|x| x.as_num()).unwrap_or(0.0);
        let wdt = (520.0 * v / mx) as i64;
        let label = c.get("label").map(|x| x.as_str()).unwrap_or("");
        out += &format!("<text x=\"24\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#f4f7fb\">{}</text><rect x=\"210\" y=\"{}\" width=\"{}\" height=\"30\" rx=\"8\" fill=\"#4ade80\"/><text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#a7b3c4\">{}</text>",
            y + 22, label, y, wdt, 222 + wdt, y + 22, v as i64);
    }
    out + "</svg>\n"
}
#[allow(dead_code)]
fn _t(_: &Json) {}
