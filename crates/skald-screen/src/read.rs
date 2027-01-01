use crate::{
    Block, Fault, Faults, Kind, Screen,
    check::{near, stranger, unknown, value},
    key, keys,
    keys::{Is, Key, SCREEN},
    preview, screen_key,
};
use std::collections::{BTreeMap, BTreeSet};
use toml::{
    Table, Value,
    de::{DeTable, DeValue},
};

type Lines = BTreeMap<String, usize>;

struct Reader<'t> {
    file: &'t str,
    text: &'t str,
    faults: Vec<Fault>,
}
impl Reader<'_> {
    fn line(&self, at: usize) -> usize {
        self.text.as_bytes()[..at.min(self.text.len())].iter().filter(|b| **b == b'\n').count() + 1
    }
    fn fault(&mut self, line: usize, text: impl Into<String>) {
        self.faults.push(Fault { file: self.file.into(), line, text: text.into() });
    }
    fn lines(&self, t: &DeTable<'_>) -> Lines {
        t.iter().map(|(k, _)| (k.get_ref().to_string(), self.line(k.span().start))).collect()
    }
    fn broken(&mut self, e: &toml::de::Error) {
        let line = e.span().map_or(1, |s| self.line(s.start));
        let text = e.message().lines().collect::<Vec<_>>().join(", ");
        self.fault(line, format!("this is not valid TOML: {text}"));
    }
    fn screen(&mut self) -> Option<Screen> {
        let spans = match DeTable::parse(self.text) {
            Ok(t) => t,
            Err(e) => {
                self.broken(&e);
                return None;
            }
        };
        let raw = match self.text.parse::<Table>() {
            Ok(t) => t,
            Err(e) => {
                self.broken(&e);
                return None;
            }
        };
        let (mut head, mut lines, mut preview) = (Table::new(), Lines::new(), None);
        let mut blocks: Vec<(usize, Lines)> = vec![];
        for (k, v) in spans.get_ref().iter() {
            let (name, line) = (k.get_ref().to_string(), self.line(k.span().start));
            match (name.as_str(), v.get_ref()) {
                ("screen", DeValue::Table(t)) => {
                    head = raw["screen"].as_table().cloned().unwrap_or_default();
                    lines = self.lines(t);
                }
                ("preview", DeValue::Table(_)) => preview = raw["preview"].as_table().cloned(),
                ("block", DeValue::Array(a)) => {
                    for b in a.iter() {
                        let lines = b.get_ref().as_table().map(|t| self.lines(t)).unwrap_or_default();
                        blocks.push((self.line(b.span().start), lines));
                    }
                }
                ("screen" | "preview", _) => self.fault(line, format!("{name} has to be a table, write [{name}]")),
                ("block", _) => self.fault(line, "a block has two brackets, write [[block]]"),
                _ => self.fault(line, format!("there is no '{name}' here, only [screen], [[block]] and [preview]")),
            }
        }
        for (k, v) in &head {
            let line = lines[k];
            match screen_key(k) {
                Some(known) => self.value(line, "[screen]", known, v, false),
                None => {
                    let all: Vec<&str> = SCREEN.iter().map(|k| k.name).collect();
                    self.fault(line, unknown("[screen]", k, &all));
                }
            }
        }
        let list = raw.get("block").and_then(Value::as_array).cloned().unwrap_or_default();
        if list.is_empty() && self.faults.is_empty() {
            self.fault(1, "there is no [[block]] yet, a screen has at least one");
        }
        let (mut out, mut seen): (Vec<Block>, BTreeSet<String>) = Default::default();
        for ((line, lines), v) in blocks.into_iter().zip(&list) {
            match v.as_table() {
                Some(t) => self.block(t, line, lines, &mut out, &mut seen),
                None => self.fault(line, "a block is a table, write [[block]]"),
            }
        }
        self.lists(&out);
        let (file, name) = (self.file.to_string(), crate::screen::stem(self.file));
        Some(Screen { file, name, head, preview, blocks: out, lines, raw })
    }
    fn value(&mut self, line: usize, of: &str, key: &Key, v: &Value, bound: bool) {
        let mut out = vec![];
        value(of, key, v, bound, &mut out);
        out.into_iter().for_each(|t| self.fault(line, t));
    }
    fn block(&mut self, t: &Table, line: usize, lines: Lines, out: &mut Vec<Block>, seen: &mut BTreeSet<String>) {
        let Some(name) = t.get("name").and_then(Value::as_str) else {
            let text = "this block has no name, write name = \"panel\" or, inside of it, name = \"panel/title\"";
            return self.fault(line, text);
        };
        let of = format!("'{name}'");
        let good = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_alphanumeric() || "_-".contains(c));
        let fresh = seen.insert(name.to_string());
        if !name.split('/').all(good) {
            return self.fault(lines["name"], format!("{of} is no name, its parts have only letters, digits, _ and -"));
        }
        if !fresh {
            return self
                .fault(lines["name"], format!("there are two blocks named {of}, give one of them another name"));
        }
        let Some(word) = t.get("kind").and_then(Value::as_str) else {
            return self.fault(line, format!("{of} has no kind, write for example kind = \"text\""));
        };
        let Some(kind) = Kind::find(word) else {
            let all: Vec<&str> = Kind::ALL.iter().map(|k| k.name()).collect();
            let more = near(word, &all).map_or_else(|| format!("only {}", all.join(", ")), |n| format!("probably {n}"));
            return self.fault(lines["kind"], format!("there is no kind '{word}', {more}"));
        };
        let up = name.rsplit_once('/').map(|(up, _)| up.to_string());
        let at = up.as_ref().and_then(|up| out.iter().position(|b| b.name == *up));
        match (&up, at) {
            (Some(up), None) if !seen.contains(up) => {
                self.fault(line, format!("{of} belongs into '{up}', and there is no block of this name above it"));
            }
            (Some(up), Some(i)) if !out[i].kind.holds() => {
                let what = out[i].kind;
                self.fault(line, format!("'{up}' is a {what} and cannot hold {of}"));
            }
            (None, _) if !out.is_empty() => {
                let first = &out[0].name;
                let text =
                    format!("{of} stands beside '{first}', and a screen has one outermost block, such as a stack");
                self.fault(line, text);
            }
            _ => {}
        }
        if up.is_none() && t.contains_key("anchor") {
            self.fault(lines["anchor"], format!("{of} holds the whole screen, its anchor belongs into [screen]"));
        }
        for need in kind.needs().iter().filter(|n| !t.contains_key(**n)) {
            self.fault(line, format!("{of} is a {kind} and needs the key '{need}'"));
        }
        let own = t.iter().filter(|(k, _)| !["name", "kind"].contains(&k.as_str()));
        for (k, v) in own {
            self.key(lines[k], &of, kind, k, v);
        }
        out.push(Block { name: name.into(), kind, values: t.clone(), line, up: at, lines });
    }
    fn key(&mut self, line: usize, of: &str, kind: Kind, name: &str, v: &Value) {
        let Some(known) = key(kind, name) else {
            let all: Vec<&str> = keys(kind).iter().map(|k| k.name).collect();
            return self.fault(line, stranger(of, kind, name, &all));
        };
        self.value(line, of, known, v, true);
        if let (Is::Narrow, Some(t)) = (known.is, v.as_table()) {
            self.narrow(line, of, kind, t);
        }
    }
    fn narrow(&mut self, line: usize, of: &str, kind: Kind, t: &Table) {
        let of = format!("narrow of {of}");
        let plain = |k: Kind| k.holds() && k != Kind::Button;
        let other = t.get("kind").map(|v| v.as_str().and_then(Kind::find).filter(|k| plain(*k) && plain(kind)));
        let kind = match other {
            Some(Some(k)) if (k == Kind::List) == (kind == Kind::List) => k,
            None => kind,
            _ => {
                return self.fault(line, format!("kind in {of} can only turn a box into another, a row into a column"));
            }
        };
        for (k, v) in t.iter().filter(|(k, _)| *k != "kind") {
            match k.as_str() {
                "name" | "text" | "key" | "each" | "narrow" => {
                    self.fault(line, format!("{of} cannot change '{k}', use two blocks with when"));
                }
                _ => self.key(line, &of, kind, k, v),
            }
        }
    }
    fn lists(&mut self, all: &[Block]) {
        for (i, b) in all.iter().enumerate().filter(|b| b.1.kind == Kind::List) {
            let n = all.iter().filter(|c| c.up == Some(i)).count();
            if n != 1 {
                self.fault(b.line, format!("'{}' is a list and needs exactly one block in it, not {n}", b.name));
            }
        }
    }
}
pub fn read(file: &str, text: &str) -> Result<Screen, Faults> {
    let mut r = Reader { file, text, faults: vec![] };
    let screen = r.screen();
    let mut faults = r.faults;
    if let Some(s) = screen {
        if faults.is_empty() {
            faults = preview::check(&s);
            faults.extend(s.unheard());
        }
        if faults.is_empty() {
            return Ok(s);
        }
    }
    faults.sort_by_key(|f| f.line);
    Err(Faults(faults))
}
