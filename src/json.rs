
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(BTreeMap<String, Json>) }
impl Json {
    pub fn get(&self, k: &str) -> Option<&Json> { if let Json::Obj(m) = self { m.get(k) } else { None } }
    pub fn as_str(&self) -> &str { if let Json::Str(s) = self { s } else { "" } }
    pub fn as_num(&self) -> f64 { if let Json::Num(n) = self { *n } else { 0.0 } }
    pub fn as_arr(&self) -> &[Json] { if let Json::Arr(a) = self { a } else { &[] } }
    pub fn to_string_compact(&self) -> String {
        match self {
            Json::Null => "null".into(),
            Json::Bool(b) => b.to_string(),
            Json::Num(n) => if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{:.2}", n) },
            Json::Str(s) => format!("\"{}\"", escape(s)),
            Json::Arr(a) => format!("[{}]", a.iter().map(|x| x.to_string_compact()).collect::<Vec<_>>().join(",")),
            Json::Obj(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("\"{}\":{}", escape(k), v.to_string_compact())).collect::<Vec<_>>().join(",")),
        }
    }
}
pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")
}
pub fn parse(input: &str) -> Result<Json, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0usize;
    let v = value(&chars, &mut i)?;
    ws(&chars, &mut i);
    if i != chars.len() { return Err("trailing characters".into()); }
    Ok(v)
}
fn ws(c: &[char], i: &mut usize) { while *i < c.len() && c[*i].is_whitespace() { *i += 1; } }
fn value(c: &[char], i: &mut usize) -> Result<Json, String> {
    ws(c, i);
    match c.get(*i) {
        Some('{') => { *i += 1; let mut m = BTreeMap::new(); ws(c, i);
            if c.get(*i) == Some(&'}') { *i += 1; return Ok(Json::Obj(m)); }
            loop { ws(c, i); let k = match value(c, i)? { Json::Str(s) => s, _ => return Err("object key".into()) };
                ws(c, i); if c.get(*i) != Some(&':') { return Err("expected :".into()); } *i += 1;
                let v = value(c, i)?; m.insert(k, v); ws(c, i);
                match c.get(*i) { Some(',') => *i += 1, Some('}') => { *i += 1; break; } _ => return Err("expected , or }".into()) } }
            Ok(Json::Obj(m)) }
        Some('[') => { *i += 1; let mut a = Vec::new(); ws(c, i);
            if c.get(*i) == Some(&']') { *i += 1; return Ok(Json::Arr(a)); }
            loop { a.push(value(c, i)?); ws(c, i);
                match c.get(*i) { Some(',') => *i += 1, Some(']') => { *i += 1; break; } _ => return Err("expected , or ]".into()) } }
            Ok(Json::Arr(a)) }
        Some('"') => { *i += 1; let mut s = String::new();
            while let Some(&ch) = c.get(*i) { *i += 1;
                match ch { '"' => return Ok(Json::Str(s)),
                    '\\' => { let e = *c.get(*i).ok_or("bad escape")?; *i += 1;
                        s.push(match e { 'n' => '\n', 't' => '\t', 'r' => '\r', 'u' => {
                            let hex: String = c[*i..*i + 4].iter().collect(); *i += 4;
                            char::from_u32(u32::from_str_radix(&hex, 16).unwrap_or(0xfffd)).unwrap_or('\u{fffd}')
                        } other => other }); }
                    other => s.push(other) } }
            Err("unterminated string".into()) }
        Some(ch) if ch.is_ascii_digit() || *ch == '-' => {
            let start = *i;
            while *i < c.len() && (c[*i].is_ascii_digit() || ".-+eE".contains(c[*i])) { *i += 1; }
            let txt: String = c[start..*i].iter().collect();
            txt.parse::<f64>().map(Json::Num).map_err(|_| "bad number".to_string()) }
        _ => { let rest: String = c[*i..].iter().take(5).collect();
            if rest.starts_with("true") { *i += 4; Ok(Json::Bool(true)) }
            else if rest.starts_with("false") { *i += 5; Ok(Json::Bool(false)) }
            else if rest.starts_with("null") { *i += 4; Ok(Json::Null) }
            else { Err("unexpected token".into()) } }
    }
}
