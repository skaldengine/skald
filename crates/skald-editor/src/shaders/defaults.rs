//! Ausprobierte Werte in den Text des Shaders schreiben: Sie werden seine Vorgaben in `struct Values`.
use super::role::Table;
use serde_json::Value;
use skald_render::{OwnKind, OwnValue};

/// Neuer Text. Was sich so nicht schreiben lässt, z. B. ein Bild, bleibt
pub fn write(text: &str, all: &[OwnValue], values: &Table) -> String {
    let mut out = String::with_capacity(text.len() + 64);
    // 0: noch nicht da, 1: in `struct Values`, 2: dahinter
    let (mut place, mut deep) = (0, 0);
    for l in text.split_inclusive('\n') {
        let code = l.find("//").unwrap_or(l.len());
        let mut line = l.to_string();
        let head: Vec<&str> = l[..code].split_whitespace().collect();
        if place == 0 && head.first() == Some(&"struct") && head.get(1).is_some_and(|w| w.starts_with("Values")) {
            place = 1;
        }
        if place == 1 {
            for (v, new) in all.iter().filter_map(|v| Some((v, literal(v, values.get(&v.name)?)?))) {
                let code = line.find("//").unwrap_or(line.len());
                if let Some((from, to)) = spot(&line[..code], &v.name) {
                    line.replace_range(from..to, &format!(" = {new}"));
                }
            }
        }
        if place == 1 {
            let of = |c: char| l[..code].matches(c).count() as i32;
            deep += of('{') - of('}');
            if of('}') > 0 && deep <= 0 {
                place = 2;
            }
        }
        out += &line;
    }
    out
}
/// Von hinter dem Namen bis zum Ende seiner Vorgabe
fn spot(code: &str, name: &str) -> Option<(usize, usize)> {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    let at = code.match_indices(name).map(|m| m.0).find(|i| {
        let (before, after) = (code[..*i].chars().next_back(), code[i + name.len()..].chars().next());
        // Davor steht seine Art oder ein Komma, nie der Anfang der Zeile
        !word(before) && !word(after) && !code[..*i].trim().is_empty()
    })?;
    let from = at + name.len();
    let mut deep = 0;
    for (i, c) in code[from..].char_indices() {
        match c {
            '(' | '{' => deep += 1,
            ')' | '}' => deep -= 1,
            ',' | ';' if deep == 0 => return Some((from, from + i)),
            _ => {}
        }
    }
    None
}
fn literal(v: &OwnValue, new: &Value) -> Option<String> {
    let number = |v: &Value| Some(short(v.as_f64()?));
    match v.kind {
        OwnKind::Bool => new.as_bool().map(|b| b.to_string()),
        OwnKind::Int => Some(format!("{}", new.as_f64()?.round())),
        OwnKind::Float(1) => number(new),
        OwnKind::Float(n) => {
            let all: Option<Vec<String>> = new.as_array()?.iter().map(number).collect();
            all.filter(|a| a.len() == n).map(|a| format!("float{n}({})", a.join(", ")))
        }
        _ => None,
    }
}
/// `0.5` und `3`, nie `0.30000001`
pub(super) fn short(v: f64) -> String {
    let t = format!("{v:.4}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.into() }
}

#[test]
fn tried_values_become_the_defaults() {
    use serde_json::json;
    let v = |name: &str, kind| OwnValue { name: name.into(), kind, default: [0.0; 4], note: String::new() };
    let all = [
        v("light", OwnKind::Float(3)),
        v("rim", OwnKind::Float(1)),
        v("n", OwnKind::Int),
        v("on", OwnKind::Bool),
        v("a", OwnKind::Float(1)),
        v("b", OwnKind::Float(1)),
        v("pic", OwnKind::Image),
    ];
    let text = "float rim = 1;\nstruct Values {\n    float3 light = float3(.5, 2, 3); // light, and rim = 2\n    \
                float rim; // 0 to 1\n    int n = 3;\n    bool on = true;\n    float a = 1, b = 2;\n    Image pic;\n};\n\
                float x = rim;\n";
    let new = json!({ "light": [1, 0.30000001192, -0.00001], "rim": 0.25, "n": 4.0, "on": false, "b": 7, "pic": "x" });
    let want = "float rim = 1;\nstruct Values {\n    float3 light = float3(1, 0.3, 0); // light, and rim = 2\n    \
                float rim = 0.25; // 0 to 1\n    int n = 4;\n    bool on = false;\n    float a = 1, b = 7;\n    \
                Image pic;\n};\nfloat x = rim;\n";
    assert_eq!(write(text, &all, new.as_object().unwrap()), want);
    assert_eq!(write(text, &all, &Table::new()), text);
    let short = "struct Values { float rim = 1; }";
    assert_eq!(write(short, &all, new.as_object().unwrap()), "struct Values { float rim = 0.25; }");
}
