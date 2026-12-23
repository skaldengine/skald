//! Die Textdateien von Godot (`.tscn`, `.tres`): Abschnitte in eckigen Klammern, darunter Zeilen `name = wert`. So steht
//! es in der Anleitung von Godot unter „TSCN file format“.
use anyhow::{Context, Result, bail, ensure};
use std::collections::HashMap;

/// So tief dürfen Werte ineinanderstecken
const DEEP: usize = 64;

#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    None,
    Flag(bool),
    Number(f64),
    Text(String),
    List(Vec<Value>),
    /// `Vector3(1, 2, 3)`, `ExtResource("1_a")`, auch Wörterbücher mit leerem Namen
    Call(String, Vec<Value>),
}
impl Value {
    pub fn number(&self) -> Option<f32> {
        if let Self::Number(x) = self { Some(*x as f32).filter(|x| x.is_finite()) } else { None }
    }
    pub fn text(&self) -> Option<&str> {
        if let Self::Text(s) = self { Some(s) } else { None }
    }
    /// Die Zahlen hinter einem Namen wie `Vector3`
    pub fn numbers<const N: usize>(&self) -> Option<[f32; N]> {
        let Self::Call(_, v) = self else { return None };
        let mut out = [0.0; N];
        for (o, x) in out.iter_mut().zip(v) {
            *o = x.number()?;
        }
        (v.len() >= N).then_some(out)
    }
    /// Verweis auf etwas anderes: ob es in einer eigenen Datei steht, und seine Nummer
    pub fn link(&self) -> Option<(bool, String)> {
        let Self::Call(n, v) = self else { return None };
        let id = match v.first()? {
            Self::Number(x) => x.to_string(),
            Self::Text(s) => s.clone(),
            _ => return None,
        };
        match n.as_str() {
            "ExtResource" => Some((true, id)),
            "SubResource" => Some((false, id)),
            _ => None,
        }
    }
}
/// Ein Abschnitt: `[tag key=value …]` und die Zeilen darunter
#[derive(Default, Debug)]
pub struct Part {
    pub tag: String,
    pub head: HashMap<String, Value>,
    pub body: HashMap<String, Value>,
}
impl Part {
    pub fn name(&self, key: &str) -> &str {
        self.head.get(key).and_then(Value::text).unwrap_or_default()
    }
}

pub fn parse(s: &str) -> Result<Vec<Part>> {
    let mut r = Reader { s: s.trim_start_matches('\u{feff}'), at: 0 };
    let mut out: Vec<Part> = vec![];
    loop {
        r.space();
        let Some(c) = r.peek() else { return Ok(out) };
        if c == '[' {
            let p = r.head();
            out.push(p.with_context(|| r.line())?);
            continue;
        }
        let p = r.pair(&['=']);
        let (k, v) = p.with_context(|| r.line())?;
        out.last_mut().context("a value stands before the first section")?.body.insert(k, v);
    }
}
struct Reader<'a> {
    s: &'a str,
    at: usize,
}
impl Reader<'_> {
    fn line(&self) -> String {
        format!("line {}", self.s[..self.at].matches('\n').count() + 1)
    }
    fn peek(&self) -> Option<char> {
        self.s[self.at..].chars().next()
    }
    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }
    /// Leeres und Bemerkungen
    fn space(&mut self) {
        while let Some(c) = self.peek() {
            if c == ';' {
                while self.next().is_some_and(|c| c != '\n') {}
            } else if c.is_whitespace() {
                self.next();
            } else {
                return;
            }
        }
    }
    fn eat(&mut self, c: char) -> bool {
        self.space();
        let yes = self.peek() == Some(c);
        if yes {
            self.next();
        }
        yes
    }
    fn need(&mut self, c: char) -> Result<()> {
        ensure!(self.eat(c), "'{c}' is missing");
        Ok(())
    }
    /// Zeichen, solange `ok` gilt
    fn word(&mut self, ok: impl Fn(char) -> bool) -> String {
        let from = self.at;
        while self.peek().is_some_and(&ok) {
            self.next();
        }
        self.s[from..self.at].to_string()
    }
    fn head(&mut self) -> Result<Part> {
        self.need('[')?;
        self.space();
        let mut p = Part { tag: self.word(|c| c.is_alphanumeric() || c == '_'), ..Default::default() };
        while !self.eat(']') {
            let (k, v) = self.pair(&['=', ']'])?;
            p.head.insert(k, v);
        }
        Ok(p)
    }
    fn pair(&mut self, stop: &[char]) -> Result<(String, Value)> {
        self.space();
        let k = match self.peek() {
            Some('"') => self.string()?,
            _ => self.word(|c| !stop.contains(&c) && c != '\n').trim().to_string(),
        };
        ensure!(!k.is_empty(), "a name is missing");
        self.need('=')?;
        Ok((k, self.value(0)?))
    }
    fn value(&mut self, deep: usize) -> Result<Value> {
        ensure!(deep < DEEP, "values are nested too deeply");
        self.space();
        Ok(match self.peek().context("the file ends in the middle of a value")? {
            '"' => Value::Text(self.string()?),
            '&' | '^' => {
                self.next();
                Value::Text(self.string()?)
            }
            '[' => {
                self.next();
                Value::List(self.list(']', deep)?)
            }
            '{' => {
                self.next();
                Value::Call(String::new(), self.list('}', deep)?)
            }
            c if c.is_ascii_digit() || "+-.".contains(c) => {
                let w = self.word(|c| c.is_ascii_alphanumeric() || "+-._".contains(c));
                Value::Number(w.parse().unwrap_or(if w.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY }))
            }
            c if c.is_alphabetic() || c == '_' => self.named(deep)?,
            c => bail!("'{c}' is no value"),
        })
    }
    fn named(&mut self, deep: usize) -> Result<Value> {
        let n = self.word(|c| c.is_alphanumeric() || c == '_');
        match n.as_str() {
            "true" => return Ok(Value::Flag(true)),
            "false" => return Ok(Value::Flag(false)),
            "null" | "nil" => return Ok(Value::None),
            "inf" | "inf_neg" | "nan" => return Ok(Value::Number(f64::INFINITY)),
            _ => {}
        }
        // `Array[ExtResource("1")]([…])`: Die Art der Einträge ist hier gleich
        if self.peek() == Some('[') {
            self.next();
            self.list(']', deep)?;
        }
        // Ohne Leeres davor: In der nächsten Zeile beginnt vielleicht schon ein neuer Abschnitt
        if self.peek() != Some('(') {
            return Ok(Value::Call(n, vec![]));
        }
        self.next();
        Ok(Value::Call(n, self.list(')', deep)?))
    }
    /// Werte bis `end`. Bei `name: wert` zählt nur der Wert
    fn list(&mut self, end: char, deep: usize) -> Result<Vec<Value>> {
        let mut out = vec![];
        while !self.eat(end) {
            let mut v = self.value(deep + 1)?;
            if self.eat(':') {
                v = self.value(deep + 1)?;
            }
            out.push(v);
            if !self.eat(',') {
                self.need(end)?;
                break;
            }
        }
        Ok(out)
    }
    fn string(&mut self) -> Result<String> {
        ensure!(self.next() == Some('"'), "a text is missing");
        let mut o = String::new();
        loop {
            match self.next().context("a text has no end")? {
                '"' => return Ok(o),
                '\\' => o.push(match self.next().context("a text has no end")? {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    c => c,
                }),
                c => o.push(c),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LEVEL: &str = r#"[gd_scene load_steps=2 format=3 uid="uid://b1"]
; eine Bemerkung
[ext_resource type="Texture2D" path="res://a \"b\".png" id="1_x"]
[node name="Wall [2]" type="MeshInstance3D" parent="." groups=["solid", &"old"]]
transform = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, -2.5, 1e-1, 3)
surface_material_override/0 = SubResource("Mat_1")
script = ExtResource( 4 )
text = "two
lines"
data = {
"a": [1, 2, true],
"b": null
}
list = Array[ExtResource("1_x")]([ExtResource("1_x")])
far = inf
"#;
    #[test]
    fn a_scene_is_read() {
        let p = parse(LEVEL).unwrap();
        assert_eq!(p.iter().map(|p| p.tag.as_str()).collect::<Vec<_>>(), ["gd_scene", "ext_resource", "node"]);
        assert_eq!((p[1].name("path"), p[2].name("name")), ("res://a \"b\".png", "Wall [2]"));
        let b = &p[2].body;
        let t = b["transform"].numbers::<12>().unwrap();
        assert_eq!((t[9], t[10], t[11]), (-2.5, 0.1, 3.0));
        assert_eq!(b["surface_material_override/0"].link(), Some((false, "Mat_1".into())));
        assert_eq!(b["script"].link(), Some((true, "4".into())));
        assert_eq!(b["text"].text(), Some("two\nlines"));
        assert!(matches!(&b["data"], Value::Call(n, v) if n.is_empty() && v.len() == 2));
        assert!(matches!(&b["list"], Value::Call(n, v) if n == "Array" && v.len() == 1));
        assert_eq!(b["far"].number(), None);
    }
    #[test]
    fn a_damaged_file_says_where() {
        assert!(format!("{:#}", parse("[node name=\"a\"]\nx = \"open").unwrap_err()).contains("line 2"));
        let deep = format!("[a]\nx = {}", "[".repeat(500));
        assert!(format!("{:#}", parse(&deep).unwrap_err()).contains("nested"));
        for bad in ["x = 1", "[node", "[a b]", "[a]\nx = )", "[a]\nx", "[a]\n= 1", "[a]\nx = \"\\"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert!(parse("").unwrap().is_empty());
    }
}
