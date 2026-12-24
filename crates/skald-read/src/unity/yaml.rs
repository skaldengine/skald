//! Die Textdateien von Unity (`.unity`, `.prefab`, `.mat`, `.meta`): eine Teilmenge von YAML, die in seiner Anleitung
//! unter „Format of Text Serialized files“ steht. Alle Werte bleiben Text, gerechnet wird erst, wo sie gebraucht werden.
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};

/// So tief dürfen Werte ineinanderstecken
const DEEP: usize = 64;

/// Ein Ding der Datei: `--- !u!4 &123 stripped`
#[derive(Clone, Debug)]
pub struct Thing {
    /// Nummer der Klasse in Unity
    pub class: u32,
    pub id: i64,
    /// Nur ein Verweis auf etwas in einem Prefab
    pub hollow: bool,
    pub j: Value,
}
/// Alle Dinge der Datei. Was unter dem Namen der Klasse steht, ist ihr Inhalt
pub fn things(s: &str) -> Result<Vec<Thing>> {
    let mut out: Vec<Thing> = vec![];
    let mut parts = s.trim_start_matches('\u{feff}').split("\n--- ");
    // Davor steht nur, welche Fassung von YAML es ist
    parts.next();
    for p in parts {
        let (head, body) = p.split_once('\n').unwrap_or((p, ""));
        let mut w = head.split_whitespace();
        let class = w.next().and_then(|c| c.strip_prefix("!u!")).and_then(|c| c.parse().ok());
        let id = w.next().and_then(|c| c.strip_prefix('&')).and_then(|c| c.parse().ok());
        let (Some(class), Some(id)) = (class, id) else { continue };
        let j = parse(body).with_context(|| format!("object {id}"))?;
        // Steht dort etwas anderes als Angaben mit Namen, ist die Datei kaputt, und das Ding hat keine
        let j = match j {
            Value::Object(o) => o.into_iter().next().map(|o| o.1).filter(Value::is_object).unwrap_or_default(),
            _ => Value::Null,
        };
        out.push(Thing { class, id, hollow: w.next() == Some("stripped"), j });
    }
    Ok(out)
}
/// Ein einzelnes Dokument
pub fn parse(s: &str) -> Result<Value> {
    let mut lines: Vec<(usize, String)> = vec![];
    let mut open = false;
    for l in s.lines() {
        let own = l.trim();
        if open && let Some(last) = lines.last_mut() {
            last.1.push(' ');
            last.1.push_str(own);
            open = unfinished(own, true);
            continue;
        }
        if own.is_empty() || own.starts_with(['%', '#']) || own == "---" || own == "..." {
            continue;
        }
        open = unfinished(own, false);
        lines.push((l.len() - l.trim_start().len(), own.to_string()));
    }
    let from = lines.first().map_or(0, |l| l.0);
    Reader { lines, at: 0 }.block(from, 0)
}
/// Hört die Zeile mitten in einem Wert in Klammern oder Anführungszeichen auf? `inside`: Sie begann schon darin
fn unfinished(s: &str, inside: bool) -> bool {
    let own = s.trim_start_matches("- ");
    let value = if inside { own } else { split(own).map_or(own, |s| s.1) };
    match (inside, value.chars().next()) {
        // Ein Wert über mehrere Zeilen endet mit dem Zeichen, das ihn schließt
        (true, _) => !value.ends_with(['}', ']', '"', '\'']),
        (_, Some('{')) => !value.ends_with('}'),
        (_, Some('[')) => !value.ends_with(']'),
        (_, Some(c @ ('"' | '\''))) => value.len() < 2 || !value.ends_with(c) || value.ends_with("\\\""),
        _ => false,
    }
}
/// `name: wert`, der Wert kann fehlen
fn split(s: &str) -> Option<(&str, &str)> {
    if s.starts_with(['{', '[', '"', '\'']) {
        return None;
    }
    s.split_once(": ").map(|(k, v)| (k, v.trim())).or_else(|| s.strip_suffix(':').map(|k| (k, "")))
}
struct Reader {
    lines: Vec<(usize, String)>,
    at: usize,
}
impl Reader {
    fn next(&self) -> Option<(usize, &str)> {
        self.lines.get(self.at).map(|l| (l.0, l.1.as_str()))
    }
    fn block(&mut self, deep: usize, level: usize) -> Result<Value> {
        ensure!(level < DEEP, "values are nested too deeply");
        match self.next() {
            Some((_, s)) if s == "-" || s.starts_with("- ") => self.list(deep, level),
            Some((_, s)) if split(s).is_some() => self.map(deep, level),
            Some((_, s)) => {
                let v = scalar(s)?;
                self.at += 1;
                Ok(v)
            }
            None => Ok(Value::Null),
        }
    }
    fn list(&mut self, deep: usize, level: usize) -> Result<Value> {
        let mut out = vec![];
        while let Some((d, s)) = self.next() {
            if d != deep || !(s == "-" || s.starts_with("- ")) {
                break;
            }
            let rest = s[1..].trim_start().to_string();
            if rest.is_empty() {
                self.at += 1;
                let below = self.next().map(|n| n.0).filter(|n| *n > deep);
                out.push(below.map_or(Ok(Value::Null), |n| self.block(n, level + 1))?);
            } else {
                // Der Rest der Zeile steht zwei Zeichen weiter rechts, wie die Zeilen, die dazugehören
                let own = deep + s.len() - rest.len();
                self.lines[self.at] = (own, rest);
                out.push(self.block(own, level + 1)?);
            }
        }
        Ok(out.into())
    }
    fn map(&mut self, deep: usize, level: usize) -> Result<Value> {
        let mut out = Map::new();
        while let Some((d, s)) = self.next() {
            let Some((k, v)) = split(s).filter(|_| d == deep && !s.starts_with("- ")) else { break };
            let (k, mut v) = (k.to_string(), v.to_string());
            self.at += 1;
            let own = if v.is_empty() {
                match self.next().map(|(d, s)| (d, s.starts_with('-'))) {
                    Some((d, _)) if d > deep => self.block(d, level + 1)?,
                    // Listen stehen in Unity nicht weiter rechts als ihr Name
                    Some((d, true)) if d == deep => self.list(d, level + 1)?,
                    _ => json!(""),
                }
            } else {
                // Langer Text geht in der nächsten Zeile weiter
                while let Some((_, more)) = self.next().filter(|n| n.0 > deep) {
                    v = format!("{v} {more}");
                    self.at += 1;
                }
                scalar(&v)?
            };
            out.insert(k, own);
        }
        ensure!(!out.is_empty(), "a value has no name");
        Ok(out.into())
    }
}
/// Ein Wert, der in einer Zeile steht
fn scalar(s: &str) -> Result<Value> {
    let mut f = Flow { s, at: 0 };
    if s.starts_with(['{', '[', '"', '\'']) { f.value(0) } else { Ok(s.into()) }
}
struct Flow<'a> {
    s: &'a str,
    at: usize,
}
impl Flow<'_> {
    fn peek(&mut self) -> Option<char> {
        let rest = &self.s[self.at..];
        self.at += rest.len() - rest.trim_start().len();
        self.s[self.at..].chars().next()
    }
    fn eat(&mut self, c: char) -> bool {
        let yes = self.peek() == Some(c);
        self.at += if yes { c.len_utf8() } else { 0 };
        yes
    }
    fn value(&mut self, level: usize) -> Result<Value> {
        ensure!(level < DEEP, "values are nested too deeply");
        match self.peek().context("a value is missing")? {
            '{' => {
                self.at += 1;
                let mut out = Map::new();
                while !self.eat('}') {
                    let k = self.word(&[':', ',', '}'])?;
                    let v = if self.eat(':') { self.value(level + 1)? } else { json!("") };
                    out.insert(k, v);
                    ensure!(self.eat(',') || self.s[self.at..].trim_start().starts_with('}'), "'}}' is missing");
                }
                Ok(out.into())
            }
            '[' => {
                self.at += 1;
                let mut out = vec![];
                while !self.eat(']') {
                    out.push(self.value(level + 1)?);
                    ensure!(self.eat(',') || self.s[self.at..].trim_start().starts_with(']'), "']' is missing");
                }
                Ok(out.into())
            }
            // `{fileID: }`: Der Wert fehlt
            ',' | '}' | ']' => Ok(json!("")),
            _ => Ok(self.word(&[',', '}', ']'])?.into()),
        }
    }
    /// Text bis zu einem dieser Zeichen, oder in Anführungszeichen
    fn word(&mut self, stop: &[char]) -> Result<String> {
        let c = self.peek().context("a value has no end")?;
        if c != '"' && c != '\'' {
            let rest = &self.s[self.at..];
            let n = rest.find(stop).unwrap_or(rest.len());
            self.at += n;
            return Ok(rest[..n].trim().to_string());
        }
        self.at += 1;
        let (mut out, mut all) = (String::new(), self.s[self.at..].char_indices().peekable());
        while let Some((i, x)) = all.next() {
            match x {
                '\\' if c == '"' => match all.next().map(|n| n.1) {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some(k @ ('u' | 'x')) => {
                        let hex: String = all.by_ref().take(if k == 'u' { 4 } else { 2 }).map(|h| h.1).collect();
                        out.push(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).unwrap_or('\u{fffd}'));
                    }
                    Some(x) => out.push(x),
                    None => break,
                },
                '\'' if c == '\'' && all.peek().is_some_and(|n| n.1 == '\'') => {
                    out.push('\'');
                    all.next();
                }
                x if x == c => {
                    self.at += i + 1;
                    return Ok(out);
                }
                x => out.push(x),
            }
        }
        anyhow::bail!("a text has no end")
    }
}

/// Eine Zahl
pub fn number(v: &Value) -> Option<f32> {
    v.as_str()?.parse::<f32>().ok().filter(|x| x.is_finite())
}
/// Schalter: `1` ist an. Fehlt er, gilt `or`
pub fn on(v: &Value, or: bool) -> bool {
    number(v).map_or(or, |x| x != 0.0)
}
/// Nummer hinter einem Verweis wie `{fileID: 123}`. 0: keiner
pub fn id(v: &Value) -> i64 {
    v["fileID"].as_str().and_then(|s| s.parse().ok()).unwrap_or(0)
}
/// Werte mit diesen Namen, wie `{x: 1, y: 2}`
pub fn numbers<const N: usize>(v: &Value, names: [&str; N], or: [f32; N]) -> [f32; N] {
    std::array::from_fn(|k| number(&v[names[k]]).unwrap_or(or[k]))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCENE: &str = "%YAML 1.1\n%TAG !u! tag:unity3d.com,2011:\n--- !u!1 &65\nGameObject:\n  m_Component:\n  \
                         - component: {fileID: 4}\n  - component: {fileID: -33}\n  m_Name: 'Bob''s: hut'\n  m_Icon: \
                         {fileID: 0}\n  m_Empty: \n--- !u!4 &-7 stripped\nTransform:\n  m_Source: {fileID: 400000, \
                         guid: 0a1b,\n    type: 3}\n  m_Long: one two\n    three\n  m_Text: \"a \\\"b\\\" \
                         \\u00e4\"\n  m_Envs:\n  - _MainTex:\n      m_Texture: {fileID: 0}\n      m_Scale: {x: 1, \
                         y: 2.5}\n  - _Bump: 3\n  m_None: []\n  m_Refs:\n  -\n    a: 1\n";
    #[test]
    fn a_scene_is_read() {
        let t = things(SCENE).unwrap();
        assert_eq!((t.len(), t[0].class, t[0].id, t[0].hollow), (2, 1, 65, false));
        assert_eq!((t[1].class, t[1].id, t[1].hollow), (4, -7, true));
        let j = &t[0].j;
        assert_eq!((j["m_Name"].as_str(), id(&j["m_Component"][1]["component"])), (Some("Bob's: hut"), -33));
        assert_eq!((id(&j["m_Icon"]), j["m_Empty"].as_str()), (0, Some("")));
        let j = &t[1].j;
        assert_eq!((id(&j["m_Source"]), j["m_Source"]["type"].as_str()), (400_000, Some("3")));
        assert_eq!((j["m_Long"].as_str(), j["m_Text"].as_str()), (Some("one two three"), Some("a \"b\" ä")));
        assert_eq!(numbers(&j["m_Envs"][0]["_MainTex"]["m_Scale"], ["x", "y", "z"], [0.0; 3]), [1.0, 2.5, 0.0]);
        assert_eq!((number(&j["m_Envs"][1]["_Bump"]), j["m_Refs"][0]["a"].as_str()), (Some(3.0), Some("1")));
        assert_eq!(j["m_None"].as_array().map(Vec::len), Some(0));
    }
    #[test]
    fn a_damaged_file_ends_with_a_message() {
        for bad in ["a: {b: 1", "a: \"x", "a: [1, 2", "a: {b: {c: }"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert!(parse(&format!("a: {}1", "[".repeat(500))).is_err());
        assert!(parse(&(0..500).map(|k| format!("{}a:\n", " ".repeat(k))).collect::<String>()).is_err());
        assert!(things("").unwrap().is_empty() && parse("").unwrap().is_null());
        // Wer hier später etwas einträgt, darf nicht an einem Text scheitern
        let t = things("%YAML\n--- !u!4 &5\nTransform: broken\n--- !u!4 &6\nTransform:\n- 1\n").unwrap();
        assert!(t.len() == 2 && t.iter().all(|t| t.j.is_null()));
    }
}
