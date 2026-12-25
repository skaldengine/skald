use super::lex::Code;
use crate::{
    scene::{MOVES, part_name, zero},
    text::{Edits, Page},
};
use anyhow::Result;

const LOOKS: [&str; 5] = ["model", "character", "sprite", "car", "prefab"];
const HAVE: [&str; 7] = ["pos", "parts", "collider", "mass", "body", "light", "name"];

struct Field<'t> {
    key: &'t str,
    from: usize,
    value: usize,
    end: usize,
}
struct Desc<'t> {
    open: usize,
    owner: Option<&'t str>,
    fields: Vec<Field<'t>>,
}
impl Desc<'_> {
    fn field(&self, key: &str) -> Option<&Field<'_>> {
        self.fields.iter().find(|f| f.key == key)
    }
}

pub fn spawn(page: &mut Page) -> Result<()> {
    let text = page.text.clone();
    let code = Code::read(&text);
    let mut s = Spawn { code: &code, edits: Edits::default(), told: vec![], high: vec![] };
    let descs: Vec<Desc> = (0..code.len()).filter_map(|i| desc(&code, i)).collect();
    descs.iter().for_each(|d| s.change(d));
    for i in 0..code.len() {
        let owner = code.name(i).filter(|n| descs.iter().any(|d| d.owner == Some(*n)));
        if owner.is_some() && code.is(i + 1, &[".", "parts", "."]) {
            s.edits.cut(code.span(i + 1, i + 3));
            s.rename(i + 4);
        }
        s.hands(i);
    }
    let Spawn { edits, told, .. } = s;
    told.into_iter().for_each(|(at, why)| page.note(at, why));
    page.apply(edits)
}

fn fields<'t>(code: &Code<'t>, open: usize) -> Vec<Field<'t>> {
    let one = |(from, end): (usize, usize)| {
        if code.word(from) == "[" && code.is(from + 2, &["]", "="]) {
            return Some(Field { key: code.string(from + 1)?, from, value: from + 4, end });
        }
        let named = code.name(from).is_some() && code.word(from + 1) == "=" && from + 2 < end;
        named.then(|| Field { key: code.word(from), from, value: from + 2, end })
    };
    code.parts(open).into_iter().filter_map(one).collect()
}
fn desc<'t>(code: &Code<'t>, open: usize) -> Option<Desc<'t>> {
    if code.word(open) != "{" || code.all[open].pair <= open {
        return None;
    }
    let fields = fields(code, open);
    let has = |keys: &[&str]| fields.iter().any(|f| keys.contains(&f.key));
    let given = open > 1 && code.word(open - 1) == "(" && matches!(code.word(open - 2), "spawn" | "copy");
    if !(given || has(&LOOKS) && has(&HAVE)) {
        return None;
    }
    let owner = (open > 2 && code.word(open - 1) == "=").then(|| code.name(open - 2)).flatten();
    Some(Desc { open, owner, fields })
}

fn stop(code: &Code, i: usize) -> bool {
    matches!(code.word(i), "," | ";")
}

struct Spawn<'t> {
    code: &'t Code<'t>,
    edits: Edits,
    told: Vec<(usize, String)>,
    high: Vec<usize>,
}
impl Spawn<'_> {
    fn note(&mut self, i: usize, why: &str) {
        self.told.push((self.code.all[i].at.start, why.into()));
    }
    fn rename(&mut self, i: usize) {
        let old = self.code.string(i).unwrap_or(self.code.word(i));
        let new = part_name(old);
        if new != old {
            let quoted = self.code.string(i).is_some();
            self.edits.put(self.code.all[i].at.clone(), if quoted { format!("\"{new}\"") } else { new });
        }
    }
    fn hands(&mut self, i: usize) {
        if !self.code.is(i, &["attach", "("]) {
            return;
        }
        for k in i + 2..self.code.all[i + 1].pair {
            let new = match self.code.string(k) {
                Some("hand") => "\"hand_r\"",
                Some("hand_links") => "\"hand_l\"",
                _ => continue,
            };
            self.edits.put(self.code.all[k].at.clone(), new);
        }
    }
    fn drop_field(&mut self, f: &Field, lone: bool) {
        let code = self.code;
        let comma = stop(code, f.end);
        let from = code.all[f.from].at.start;
        let to = if comma { code.all[f.end].at.end } else { code.all[f.end - 1].at.end };
        let before = &code.text[..from];
        let start = before.rfind('\n').map_or(0, |n| n + 1);
        let end = code.text[to..].find('\n').map_or(code.text.len(), |n| to + n);
        let alone = before[start..].trim().is_empty() && code.text[to..end].trim().is_empty();
        let blanks = code.text[to..end].len() - code.text[to..end].trim_start().len();
        if alone {
            self.edits.cut(start..(end + 1).min(code.text.len()));
        } else if lone && !comma && stop(code, f.from - 1) {
            self.edits.cut(code.all[f.from - 1].at.start..to);
        } else {
            self.edits.cut(from..to + blanks);
        }
    }
    fn change(&mut self, d: &Desc) {
        if let Some(f) = d.field("parts") {
            self.parts(d, f);
        }
        if let Some(f) = d.field("body") {
            self.edits.put(self.code.all[f.from].at.clone(), "body2d");
        }
        let moves = self.collider(d);
        if let Some(f) = d.field("mass") {
            let raw = &self.code.text[self.code.span(f.value, f.end)];
            if zero(raw) {
                self.drop_field(f, true);
            } else {
                let all: String = moves.iter().map(|m| format!(", {m}")).collect();
                let at = self.code.span(f.from, f.end);
                self.edits.put(at.start..self.code.all[f.value].at.start, "body = { mass = ");
                self.edits.add(at.end, format!("{all} }}"));
            }
        } else if !moves.is_empty() {
            self.note(
                d.open,
                "fast, gravity, drag, spin_drag, lock and center did nothing without a mass and are gone",
            );
        }
        if let Some(f) = d.field("light") {
            self.light(f.value, f.end);
        }
        if let Some(f) = d.field("set") {
            self.note(f.from, "look at the names and keys in this set, they are those of the new prefab now");
        }
    }
    fn parts(&mut self, d: &Desc, f: &Field) {
        let code = self.code;
        if code.word(f.value) == "{" && code.after(f.value) == f.end {
            let own = fields(code, f.value);
            own.iter().for_each(|p| self.rename(if code.word(p.from) == "[" { p.from + 1 } else { p.from }));
            let all = code.parts(f.value);
            if all.len() != own.len() {
                self.note(f.from, "write the parts in here as components of the object, one key for each");
                return;
            }
            let (Some(first), Some(last)) = (all.first(), all.last()) else { return self.drop_field(f, true) };
            let (open, close) = (code.all[f.value].at.end, code.all[f.end - 1].at.clone());
            let gap = &code.text[open..code.all[first.0].at.start];
            self.edits.cut(code.all[f.from].at.start..open + gap.len() - gap.trim_start().len());
            let end = code.all[last.1 - 1].at.end;
            if code.text[end..close.start].trim_matches([',', ';', ' ', '\t', '\n']).is_empty() {
                self.edits.cut(end..close.end);
            } else {
                if stop(code, last.1) {
                    self.edits.cut(code.all[last.1].at.clone());
                }
                self.edits.cut(close);
            }
            return;
        }
        let local = code.name(f.value).filter(|_| f.end == f.value + 1);
        let made = local.and_then(|n| (0..d.open).rev().find(|i| code.is(*i, &["local", n, "=", "{"])));
        let (Some(name), Some(made)) = (local, made) else {
            self.note(f.from, "write the parts in here as components of the object, one key for each");
            return;
        };
        let own: Vec<String> =
            fields(code, made + 3).iter().map(|p| format!("{} = {name}.{}", part_name(p.key), p.key)).collect();
        self.edits.put(code.span(f.from, f.end), own.join(", "));
    }
    fn collider(&mut self, d: &Desc) -> Vec<String> {
        let code = self.code;
        let Some(f) = d.field("collider").filter(|f| code.word(f.value) == "{") else { return vec![] };
        let all = fields(code, f.value);
        let go: Vec<&Field> = all.iter().filter(|m| MOVES.contains(&m.key)).collect();
        go.iter().for_each(|m| self.drop_field(m, go.len() == 1));
        go.iter().map(|m| code.text[code.span(m.from, m.end)].to_string()).collect()
    }
    fn light(&mut self, from: usize, end: usize) {
        let code = self.code;
        let mut i = from;
        let mut seen = false;
        while i < end {
            if code.word(i) == "{" && code.word(i - 1) != "(" {
                self.high(i);
                (i, seen) = (code.after(i), true);
            } else {
                i += 1;
            }
        }
        if seen || code.word(from) == "nil" {
            return;
        }
        let name = code.name(from).filter(|_| end == from + 1);
        let made = name.and_then(|n| (0..from).rev().find(|i| code.is(*i, &["local", n, "=", "{"])));
        match made {
            Some(made) => self.high(made + 3),
            None => self.note(from, "a light without pos stood 1 m above its object, write pos = { 0, 1, 0 } into it"),
        }
    }
    fn high(&mut self, open: usize) {
        let known = fields(self.code, open).iter().any(|f| f.key == "pos");
        if known || self.high.contains(&open) {
            return;
        }
        self.high.push(open);
        let more = if self.code.all[open].pair == open + 1 { " " } else { "," };
        self.edits.add(self.code.all[open].at.end, format!(" pos = {{ 0, 1, 0 }}{more}"));
    }
}
