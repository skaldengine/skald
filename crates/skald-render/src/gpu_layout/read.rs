//! Strukturen und Schalter aus Quelltexten lesen, in Rust und in Slang.
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// Eine einzelne Zahl im Speicher
#[derive(Clone)]
pub struct Cell {
    pub name: String,
    pub size: usize,
    pub float: bool,
}
/// Quelltexte einer Sprache: Pfad und Wörter
pub struct Code(Vec<(String, Vec<String>)>);

/// Wörter und einzelne Zeichen, ohne Kommentare und Zeilen mit `#`
fn words(text: &str) -> Vec<String> {
    let mut out = vec![];
    for line in text.lines().filter(|l| !l.trim_start().starts_with('#')) {
        let mut word = String::new();
        for c in line.split("//").next().unwrap_or("").chars().chain([' ']) {
            if c.is_alphanumeric() || c == '_' {
                word.push(c);
                continue;
            }
            if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
            if !c.is_whitespace() {
                out.push(c.to_string());
            }
        }
    }
    out
}
/// Zahl, Bytes und Gleitkomma eines Grundtyps: `float3`, `[f32; 3]` steht darüber, `Vec3`
fn base(kind: &str) -> Option<(usize, usize, bool)> {
    let one = |k: &str| match k {
        "float" | "f32" | "Vec" => Some((4, true)),
        "uint" | "int" | "u32" | "i32" => Some((4, false)),
        "uint64_t" | "Address" | "u64" => Some((8, false)),
        "uint16_t" | "int16_t" | "u16" | "i16" => Some((2, false)),
        "half" => Some((2, true)),
        _ => None,
    };
    if let Some((size, float)) = one(kind) {
        return Some((1, size, float));
    }
    let at = kind.find(|c: char| c.is_ascii_digit())?;
    let (size, float) = one(&kind[..at])?;
    let count = kind[at..].split('x').map(|n| n.parse::<usize>().ok()).product::<Option<usize>>()?;
    Some((count, size, float))
}
/// Was in den Klammern hinter `struct name` steht
fn body<'a>(words: &'a [String], name: &str) -> Option<&'a [String]> {
    let at = words.windows(2).position(|w| w[0] == "struct" && w[1] == name)?;
    let from = at + words[at..].iter().position(|w| w == "{")? + 1;
    let mut depth = 1;
    let len = words[from..].iter().position(|w| {
        match w.as_str() {
            "{" => depth += 1,
            "}" => depth -= 1,
            _ => {}
        }
        depth == 0
    })?;
    Some(&words[from..from + len])
}
fn walk(dir: &Path, end: &str, out: &mut Vec<PathBuf>) {
    for f in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()) {
        if f.is_dir() {
            walk(&f, end, out);
        } else if f.extension().is_some_and(|e| e == end) {
            out.push(f);
        }
    }
}

impl Code {
    pub fn read(dir: &str, end: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
        let mut files = vec![];
        walk(&root, end, &mut files);
        files.sort();
        let text = |f: &PathBuf| std::fs::read_to_string(f).unwrap();
        // Ein Stück von `Frame` steht als Makro in einer anderen Datei
        let clear = files.iter().find(|f| f.ends_with("common_clear.slang")).map(|f| macro_of(&text(f)));
        let one = |f: &PathBuf| {
            let name = f.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
            let all = text(f);
            (name, words(&clear.as_ref().map_or_else(|| all.clone(), |c| all.replace("CLEAR_FRAME", c))))
        };
        Self(files.iter().map(one).collect())
    }
    /// Alle Zahlen einer Struktur. Gesucht wird zuerst in `file`, dann überall
    pub fn cells(&self, file: &str, name: &str) -> Vec<Cell> {
        let own = self.0.iter().filter(|f| f.0 == file);
        let Some((file, body)) = own.chain(&self.0).find_map(|(f, w)| Some((f, body(w, name)?))) else {
            panic!("there is no struct {name} for {file}")
        };
        if file.ends_with(".rs") { self.rust(file, body) } else { self.slang(file, body) }
    }
    fn rust(&self, file: &str, body: &[String]) -> Vec<Cell> {
        let (mut out, mut depth, mut from) = (vec![], 0, 0);
        for (i, w) in body.iter().enumerate() {
            match w.as_str() {
                "[" | "(" | "<" => depth += 1,
                "]" | ")" | ">" => depth -= 1,
                _ => {}
            }
            if depth == 0 && (w == "," || i + 1 == body.len()) {
                let field = &body[from..i + usize::from(w != ",")];
                from = i + 1;
                let Some(colon) = field.iter().position(|w| w == ":") else { continue };
                out.extend(named(&field[colon - 1], self.kind(file, &field[colon + 1..])));
            }
        }
        out
    }
    /// Ein Typ in Rust: `f32`, `[[f32; 4]; 3]` oder eine andere Struktur
    fn kind(&self, file: &str, t: &[String]) -> Vec<Cell> {
        if t[0] != "[" {
            return self.plain(file, t.last().unwrap());
        }
        let semi = t.iter().rposition(|w| w == ";").unwrap();
        let count = self.number(file, &t[semi + 1..t.len() - 1]);
        repeat(&self.kind(file, &t[1..semi]), count)
    }
    fn slang(&self, file: &str, body: &[String]) -> Vec<Cell> {
        let (mut out, mut depth) = (vec![], 0);
        let mut line: Vec<&String> = vec![];
        for w in body {
            match w.as_str() {
                "{" => depth += 1,
                "}" => {
                    // Eine Funktion ist zu Ende
                    depth -= 1;
                    line.clear();
                }
                ";" if depth == 0 => {
                    let line = std::mem::take(&mut line);
                    if line.is_empty() || line.iter().any(|w| *w == "static" || *w == "(") {
                        continue;
                    }
                    let view = ["Ref", "MeshRef"].contains(&line[0].as_str());
                    let pointer = view || line.iter().any(|w| *w == "*");
                    let from = if view { line.iter().position(|w| *w == ">").unwrap() + 1 } else { 1 };
                    for one in line[from..].split(|w| *w == ",") {
                        let mut one = one.iter().skip_while(|w| **w == "*");
                        let name = one.next().unwrap();
                        let count: usize = one.filter_map(|w| w.parse::<usize>().ok()).product();
                        let kind = if pointer {
                            vec![Cell { name: String::new(), size: 8, float: false }]
                        } else {
                            self.plain(file, line[0])
                        };
                        out.extend(named(name, repeat(&kind, count)));
                    }
                }
                _ if depth == 0 => line.push(w),
                _ => {}
            }
        }
        out
    }
    fn plain(&self, file: &str, kind: &str) -> Vec<Cell> {
        match base(kind) {
            Some((n, size, float)) => vec![Cell { name: String::new(), size, float }; n],
            None => self.cells(file, kind),
        }
    }
    /// Länge eines Feldes: `4`, `LEVELS` oder `STEPS / 2`
    fn number(&self, file: &str, t: &[String]) -> usize {
        let own = self.0.iter().filter(|f| f.0 == file);
        let known = |w: &[String]| {
            let here = w[0] == "const" && w[1] == t[0] && w[4] == "=";
            here.then(|| w[5].parse::<usize>().ok()).flatten()
        };
        let n = t[0].parse::<usize>().ok();
        let n = n.or_else(|| own.chain(&self.0).flat_map(|f| f.1.windows(6)).find_map(known));
        let n = n.unwrap_or_else(|| panic!("{file}: the length {} is not known", t[0]));
        if t.len() == 3 && t[1] == "/" { n / t[2].parse::<usize>().unwrap() } else { n }
    }
    /// Schalter mit ihren Werten
    pub fn flags(&self) -> BTreeMap<String, u32> {
        let mut out = BTreeMap::new();
        for w in self.0.iter().flat_map(|f| f.1.split(|w| w == ";")) {
            let Some(at) = w.iter().position(|w| w == "const") else { continue };
            for one in w[at + 1..].split(|w| w == ",") {
                let Some(is) = one.iter().position(|w| w == "=") else { continue };
                let name = one.iter().find(|w| ["I_", "T_", "FX_"].iter().any(|k| w.starts_with(*k)));
                let num = |w: &String| w.trim_end_matches('u').parse::<u32>().ok();
                let value = match &one[is + 1..] {
                    [a] => num(a),
                    [a, x, y, b] if x == "<" && y == "<" => num(a).zip(num(b)).map(|(a, b)| a << b),
                    _ => None,
                };
                out.extend(name.cloned().zip(value));
            }
        }
        out
    }
}
/// Der Rest der Zeile hinter `#define CLEAR_FRAME` und ihre Fortsetzung
fn macro_of(text: &str) -> String {
    let mut out = String::new();
    for line in text.split("#define CLEAR_FRAME").nth(1).unwrap().lines() {
        out += line.trim_end_matches('\\');
        if !line.ends_with('\\') {
            break;
        }
    }
    out
}
fn repeat(one: &[Cell], count: usize) -> Vec<Cell> {
    (0..count).flat_map(|_| one.iter().cloned()).collect()
}
fn named(name: &str, mut all: Vec<Cell>) -> Vec<Cell> {
    all.iter_mut().for_each(|c| c.name = format!("{name} {}", c.name).trim_end().into());
    all
}
