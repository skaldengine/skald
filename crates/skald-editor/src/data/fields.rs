//! Felder einer Tabelle, die der Editor nicht einzeln kennt: aus dem, was dasteht, und dem, was die Anleitung nennt.
//! Erklärungen kommen von dort oder aus dem Kommentar neben dem Schlüssel.
use super::{
    figure, kinds,
    list::{self, quoted},
    words::{self, Word, keep},
};
use crate::{
    asset::AssetKind,
    inspector::{hints::Hint, names, ramp, schema},
};
use skald_edit::{Info, Kind, Project, ThingId, Value};
use std::collections::HashMap;

/// Mehr Einträge einer Liste stehen nicht als Felder da
const MOST: usize = 40;

/// `at`: nur diese Tabelle im Stück, `music` in `[bus.music]`, leer: alles
pub fn fields(p: &Project, i: &Info, at: &str) -> Vec<schema::Field> {
    let part = kinds::of(&i.file).part(&list::full(&i.key, at));
    if part.is_some_and(|p| p.at == "env") {
        return mood(&i.key);
    }
    let v = if at.is_empty() { p.values(i.id).cloned() } else { p.get(i.id, at) };
    let said = comments(&p.source(i.id).unwrap_or_default());
    let mut m = Make { file: &i.file, key: &i.key, base: at, said, out: vec![] };
    m.top(at, &v.unwrap_or_default(), part.map_or("", |p| p.at));
    figure::refine(p, i, at, &mut m.out);
    m.out
}
/// Stimmungen haben die Felder der Umgebung. `[grade]` ist hier eine eigene Tabelle
fn mood(key: &str) -> Vec<schema::Field> {
    let all = schema::fields(Kind::Table, "env").iter();
    let own = all.filter_map(|f| {
        let path = match key {
            "" => (!f.path.contains('.')).then_some(f.path.as_str())?,
            k => f.path.strip_prefix(k)?.strip_prefix('.')?,
        };
        Some(schema::Field { path: path.into(), part: None, ..f.clone() })
    });
    own.collect()
}
/// Eine andere Art, etwa einer Schicht der Landschaft: Was nur die alte kannte, nähme die Engine nicht mehr an
pub fn strip(p: &mut Project, id: ThingId) -> anyhow::Result<()> {
    let Some(i) = p.info(id) else { return Ok(()) };
    let at = kinds::of(&i.file).part(&i.key).map_or("", |p| p.at);
    let v = p.values(id).cloned().unwrap_or_default();
    let own = words::table(&format!("{at}:{}", v["kind"].as_str().unwrap_or_default()));
    if own.is_empty() {
        return Ok(());
    }
    let good = |k: &str| words::table(at).iter().chain(own).any(|w| w.key == k);
    let bad = v.as_object().into_iter().flatten().filter(|(k, _)| !good(k));
    bad.into_iter().try_for_each(|(k, _)| p.unset(id, &quoted(k)))
}
/// Zahlen, die nur ganz etwas bedeuten. Alle anderen dieser Seiten ziehen sich fein
const WHOLE: [&str; 8] = ["seed", "octaves", "slots", "lanes", "sectors", "order", "light_steps", "texels"];
/// Listen von Tabellen: Sie entstehen nicht aus einer leeren Tabelle
const LISTS: [&str; 1] = ["place"];
static NONE: Value = Value::Null;

struct Make<'a> {
    file: &'a str,
    /// `spline`
    key: &'a str,
    /// Weg der gezeigten Tabelle, er steht in keiner Überschrift
    base: &'a str,
    said: HashMap<String, String>,
    out: Vec<schema::Field>,
}
impl Make<'_> {
    /// `[[pair."boot/stone"]]` ist selbst schon eine Liste
    fn top(&mut self, path: &str, v: &Value, at: &str) {
        match v.as_array() {
            Some(a) => a.iter().enumerate().take(MOST).for_each(|(i, v)| {
                let path = format!("{path}.{i}");
                self.walk(&path, v, at, Some(&path));
            }),
            None => self.walk(path, v, at, None),
        }
    }
    /// `at`: Tabelle der Anleitung. `part`: Diese Tabelle lässt sich als Ganzes entfernen
    fn walk(&mut self, path: &str, v: &Value, at: &str, part: Option<&str>) {
        let join = |k: &str| if path.is_empty() { k.to_string() } else { format!("{path}.{k}") };
        // Arten derselben Tabelle haben eigene Schlüssel: `land#layers:hills`
        let sort = v.get("kind").and_then(|k| k.as_str()).map_or(&[][..], |k| words::table(&format!("{at}:{k}")));
        let known = || words::table(at).iter().chain(sort);
        let below = path.strip_prefix(self.base).unwrap_or(path).trim_start_matches('.');
        let section = keep(&section(below, v));
        let empty = Default::default();
        let have = v.as_object().unwrap_or(&empty);
        let own = have.iter().filter(|(k, _)| !known().any(|w| w.key == **k)).map(|(k, v)| (k, None, Some(v)));
        let mut deep: Vec<(&String, &Value, String)> = vec![];
        for (k, w, v) in known().map(|w| (&w.key, Some(w), have.get(&w.key))).chain(own) {
            let (table, sure) = self.below(at, &join(k), k);
            match v {
                Some(v) if nested(v) || sure && v.is_object() => deep.push((k, v, table)),
                // Fehlt, steht aber in der Anleitung: eine Überschrift mit einem Plus
                None if sure && w.is_some() && !LISTS.contains(&k.as_str()) => deep.push((k, &NONE, table)),
                _ => self.out.push(self.field(join(&quoted(k)), section, part, w, v)),
            }
        }
        for (k, v, at) in deep {
            let path = join(&quoted(k));
            match v.as_array() {
                Some(a) => a.iter().enumerate().take(MOST).for_each(|(i, v)| {
                    let path = format!("{path}.{i}");
                    self.walk(&path, v, &at, Some(&path));
                }),
                None => self.walk(&path, v, &at, Some(&path)),
            }
        }
    }
    /// Tabelle der Anleitung für eine Tabelle in dieser, und ob sie dort unter ihrem ganzen Weg steht
    fn below(&self, at: &str, path: &str, k: &str) -> (String, bool) {
        let page = at.split_once('#').map_or("", |a| a.0);
        let way: Vec<&str> = path.split('.').filter(|p| p.parse::<usize>().is_err()).collect();
        let whole = format!("{page}#{}", list::full(self.key, &way.join(".")));
        let near = format!("{page}#{k}");
        let sure = ["land", "racing", "2d"].contains(&page) && !words::table(&whole).is_empty();
        if sure { (whole, true) } else { (near, page == "land" && k == "where") }
    }
    fn field(
        &self,
        path: String,
        section: &'static str,
        part: Option<&str>,
        w: Option<&Word>,
        v: Option<&Value>,
    ) -> schema::Field {
        let mut default = w.map_or(Value::Null, |w| w.default.clone());
        let fine = ["lands/", "tracks/", "scenes/", "biomes/"].iter().any(|d| self.file.starts_with(d));
        if fine && w.is_some_and(|w| default.is_i64() && !WHOLE.contains(&w.key.as_str())) {
            default = default.as_f64().map_or(Value::Null, Value::from);
        }
        let said = self.said.get(&path).map_or("", |t| keep(t));
        let help = match w.map_or("", |w| w.help) {
            "" => said,
            h if said.is_empty() => h,
            h => keep(&format!("{h}\n{said}")),
        };
        let key = path.rsplit('.').next().unwrap_or(&path).trim_matches('"');
        let kind = v.filter(|v| !v.is_null()).unwrap_or(&default);
        let hint = match w {
            Some(w) if !w.choice.is_empty() => Hint::Choice(w.choice),
            Some(w) if w.texts => Hint::Words,
            _ => hint(self.file, key, kind, help),
        };
        let mark = if w.is_some_and(|w| w.need) && v.is_none() { " (needed)" } else { "" };
        let title = format!("{}{mark}", names::plain(&path));
        let part = part.map(String::from);
        schema::Field { title, section, part, shown: default.clone(), default, help, hint, path }
    }
}
/// Tabellen und Listen von Tabellen werden zu eigenen Abschnitten
fn nested(v: &Value) -> bool {
    match v {
        Value::Object(o) => !o.is_empty(),
        Value::Array(a) => !a.is_empty() && a.iter().all(|v| v.is_object()),
        _ => false,
    }
}
/// `duck.1` wird `Duck 2`, dahinter sein Name, wenn es einen hat
fn section(path: &str, v: &Value) -> String {
    let words: Vec<String> =
        path.split('.').map(|p| p.parse::<usize>().map_or(p.into(), |n| (n + 1).to_string())).collect();
    let name = names::plain(&words.join(" "));
    match list::name(v) {
        _ if path.is_empty() => "Values".into(),
        Some(n) => format!("{name}: {n}"),
        None => name,
    }
}
fn hint(file: &str, key: &str, v: &Value, help: &str) -> Hint {
    let numbers = |a: &[Value]| a.iter().all(|x| x.is_number());
    let last = |ends: &[&str]| ends.iter().any(|e| key == *e || key.strip_suffix(e).is_some_and(|k| k.ends_with('_')));
    match v {
        Value::Array(a) if last(&["color", "colour", "tint"]) && numbers(a) && a.len() == 3 => Hint::Color,
        Value::Array(a) if last(&["color", "colour", "tint"]) && numbers(a) && a.len() == 4 => Hint::Tint,
        Value::Array(a) if numbers(a) && a.len() == 3 && unit(help) == " m" => Hint::Step(0.01, " m"),
        Value::Array(a) if a.is_empty() => Hint::Free,
        Value::Array(a) if a.iter().all(|w| w.as_str().is_some_and(|w| !w.contains([' ', ',']))) => Hint::Words,
        Value::Array(_) if ramp::fits(v) => Hint::Ramp,
        // Kennlinie: Die ersten Zahlen steigen
        Value::Array(a) if a.len() > 1 && pairs(a) => Hint::Curve(&["at", "value"], &[[0.0, 0.0], [1.0, 1.0]]),
        Value::Array(a) => match a.first().and_then(|p| p.as_array()).map(|p| p.len()) {
            // Zeilen gleich vieler Zahlen: `[[0, 1], [0.5, 2]]`
            Some(n @ 1..=6) if a.iter().all(|p| p.as_array().is_some_and(|p| p.len() == n && numbers(p))) => {
                Hint::Points(&["1", "2", "3", "4", "5", "6"][..n])
            }
            _ => Hint::Auto,
        },
        Value::String(t) if t.contains('\n') || t.len() > 60 => Hint::Text,
        Value::Number(_) if ["0 to 1", "0–1", "0-1"].iter().any(|t| help.contains(t)) => Hint::Range(0.0, 1.0, ""),
        // Große Zahlen in größeren Schritten
        Value::Number(n) => Hint::Step((n.as_f64().unwrap_or(0.0).abs() as f32 * 0.005).clamp(0.005, 5.0), unit(help)),
        _ => match key {
            "model" => Hint::Asset(AssetKind::Model),
            "character" => Hint::Asset(AssetKind::Character),
            "sound" if !file.starts_with("sound") => Hint::Asset(AssetKind::Sound),
            "text" | "after" | "help" => Hint::Text,
            _ => Hint::Free,
        },
    }
}
fn pairs(a: &[Value]) -> bool {
    let two = |p: &Value| p.as_array().is_some_and(|p| p.len() == 2 && p.iter().all(|x| x.is_number()));
    a.iter().all(two) && a.windows(2).all(|w| w[0][0].as_f64() < w[1][0].as_f64())
}
/// Einheit aus der Erklärung
fn unit(help: &str) -> &'static str {
    let h = format!(" {} ", help.to_lowercase());
    let has = |all: &[&str]| all.iter().any(|t| h.contains(t));
    match () {
        _ if has(&["m/s²"]) => " m/s²",
        _ if has(&["m/s"]) => " m/s",
        _ if has(&["degrees per second", "grad je sekunde", "°/s"]) => "°/s",
        _ if has(&["degrees", " grad "]) => "°",
        _ if has(&["seconds", "sekunden"]) => " s",
        _ if has(&[" metres", " meter"]) => " m",
        _ if has(&["in db", "(db)"]) => " dB",
        _ => "",
    }
}
/// Kommentar hinter oder über einem Schlüssel. Über einer Tabelle: unter ihrem Weg im Stück, leer für das Stück selbst
pub fn comments(text: &str) -> HashMap<String, String> {
    let (mut out, mut above) = (HashMap::new(), String::new());
    let mut at = String::new();
    for l in text.lines().map(str::trim) {
        if let Some(t) = l.strip_prefix('#') {
            above = format!("{above} {}", t.trim_matches(['#', ' ', '-'])).trim().into();
            continue;
        }
        if let Some(h) = header(l) {
            at = list::rest(h).into();
            if !above.is_empty() {
                out.entry(at.clone()).or_insert(std::mem::take(&mut above));
            }
            continue;
        }
        if let Some((k, v)) = l.split_once('=').filter(|_| !l.starts_with(['[', '{', '"', '\''])) {
            let behind = tail(v).unwrap_or_default();
            let all = [above.as_str(), behind].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
            if !all.is_empty() {
                out.insert(list::full(&at, k.trim()), all);
            }
        }
        above.clear();
    }
    out
}
/// `[bus.music]   # leise`: der Weg darin. Zeilen einer Liste fangen auch mit einer Klammer an, haben aber Kommas
pub fn header(l: &str) -> Option<&str> {
    let l = l.trim();
    let end = l.find(']')?;
    let rest = l[end..].trim_start_matches(']').trim_start();
    let path = l[..end].strip_prefix('[')?.trim_start_matches('[').trim();
    let good = !path.is_empty() && !path.contains([',', '=', '[', '{']) && (rest.is_empty() || rest.starts_with('#'));
    (good && path.parse::<f64>().is_err()).then_some(path)
}
/// Was in einer Zeile hinter `#` steht, wenn es nicht in einem Text steckt
fn tail(v: &str) -> Option<&str> {
    let (mut quote, mut skip) = (None, false);
    for (i, c) in v.char_indices() {
        match (quote, c) {
            _ if skip => skip = false,
            (Some('"'), '\\') => skip = true,
            (Some(q), c) if q == c => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '#') => return Some(v[i + 1..].trim()),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;
    #[test]
    fn comments_explain_their_key() {
        let c = comments("# all of it\nspeed = 4.7   # m/s\nname = \"a # b\" # said\n\n[x]\ny = 1");
        assert_eq!(c["speed"], "all of it\nm/s");
        assert_eq!(c["name"], "said");
        let c = comments("# Mix\n[bus.music]\nvolume = -4 # dB\n# Loud\n[bus.fx]\nvolume = 1\na = [\n[1, 2],\n[3]\n]");
        assert_eq!((c["music"].as_str(), c["music.volume"].as_str(), c["fx"].as_str()), ("Mix", "dB", "Loud"));
        assert!(!c.contains_key("fx.volume"));
    }
    #[test]
    fn values_say_how_they_look() {
        assert_eq!(hint("a", "outline_color", &json!([0, 0, 0, 1]), ""), Hint::Tint);
        assert_eq!(hint("a", "enemies", &json!(["wolf", "boss"]), ""), Hint::Words);
        assert_eq!(hint("a", "curve", &json!([[0, 1], [0, 2]]), ""), Hint::Points(&["1", "2"]));
        assert!(matches!(hint("a", "torque", &json!([[0, 1], [900, 240]]), ""), Hint::Curve(..)));
        assert_eq!(hint("a", "turn", &json!(720), "Grad je Sekunde, frei"), Hint::Step(3.6, "°/s"));
        assert_eq!(hint("a", "x", &Value::Null, ""), Hint::Free);
    }
}
