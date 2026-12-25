use super::{
    block::{Block, blocks},
    index::{Index, Kind},
    ways::{To, Way, Ways, zero},
};
use crate::text::{Edits, Entry, Page, Table, above, elements, items, keys, notes, plain, quote};
use anyhow::Result;

const HIGH: &str = "[0, 1, 0]";

pub fn turn(page: &mut Page, index: &Index) -> Result<()> {
    let (tables, text) = (page.tables(), page.text.clone());
    let mut turned = Turned { text: &text, edits: Edits::default(), told: vec![], moved: String::new() };
    for b in blocks(&tables) {
        let kind = Kind::of(&b);
        if kind != Kind::Other {
            turned.block(&b, kind, index);
        }
    }
    let Turned { edits, told, .. } = turned;
    told.into_iter().for_each(|(at, why)| page.note(at, why));
    page.apply(edits)
}

struct Turned<'t> {
    text: &'t str,
    edits: Edits,
    told: Vec<(usize, String)>,
    moved: String,
}
#[derive(Default)]
struct Lines {
    notes: Vec<String>,
    keys: Vec<(Way, String)>,
}
impl Lines {
    fn text(self, indent: &str, note: Option<&str>) -> String {
        let mut out = String::new();
        self.notes.iter().for_each(|n| out += &format!("{indent}{n}\n"));
        let mut note = note;
        for (way, raw) in &self.keys {
            let note = note.take().map(|n| format!(" {n}")).unwrap_or_default();
            out += &format!("{indent}{} = {raw}{note}\n", keys(way));
        }
        out + &note.map(|n| format!("{indent}{n}\n")).unwrap_or_default()
    }
}
impl<'t> Turned<'t> {
    fn raw(&self, e: &Entry) -> &'t str {
        &self.text[e.value.clone()]
    }
    fn block(&mut self, b: &Block, kind: Kind, index: &Index) {
        let prefab = b.entry("prefab").and_then(|e| plain(self.raw(e)));
        let word = if kind == Kind::Place { "place" } else { "object" };
        self.edits.put(b.root.head[0].at.clone(), word);
        let mut first = String::new();
        if kind == Kind::Light {
            if b.entry("pos").is_none() {
                first += &format!("pos = {HIGH}\n");
            }
        } else if kind != Kind::Copy {
            first += &self.high(b);
        }
        if !first.is_empty() {
            self.edits.add_lines(self.text, b.root.line.end, &first);
        }
        let heavy = b.entry("mass").is_some_and(|m| !zero(self.raw(m)));
        let ways = Ways { index, kind, prefab: prefab.as_deref(), heavy };
        self.moved.clear();
        let place = |(t, e): (&Table, &Entry)| matches!(t.way(e)[0].as_str(), "name" | "pos" | "group");
        if kind == Kind::Light && b.all().all(place) {
            self.moved += "light = true\n";
        }
        let without = self.without(b, &ways);
        for e in &b.root.entries {
            if e.names().eq(["without"]) && prefab.is_some() {
                self.left_out(e, without.as_deref());
                continue;
            }
            self.entry(&ways, e);
        }
        if let Some(list) = without.filter(|_| b.entry("without").is_none()) {
            self.moved += &format!("without = {list}\n");
        }
        b.subs.iter().for_each(|t| self.table(&ways, t, word));
        self.new_lights(b, &ways);
        if !self.moved.is_empty() {
            let lines = std::mem::take(&mut self.moved);
            self.edits.add_lines(self.text, b.root.end(), &lines);
        }
    }
    fn new_lights(&mut self, b: &Block, ways: &Ways) {
        let mut done: Vec<Way> = vec![];
        for (t, e) in b.all() {
            let way = t.way(e);
            if way.len() < 3 || way[0] != "set" || way[2] != "light" || !ways.dark(&way[1]) {
                continue;
            }
            let pos = [&way[..3], &["pos".to_string()]].concat();
            let given = b.all().any(|(t, e)| t.way(e) == pos) || self.raw(e).contains("pos");
            if let To::Way(new) = ways.to(&pos, "")
                && !given
                && !done.contains(&new)
            {
                let line = keys(&new);
                let why = format!("this light is new in the copy and stood 1 m higher, add {line} = {HIGH}");
                self.told.push((e.lines.start, why));
                done.push(new);
            }
        }
    }
    fn high(&mut self, b: &Block) -> String {
        let ways: Vec<(Way, &Entry)> = b.all().map(|(t, e)| (t.way(e), e)).filter(|(w, _)| w[0] == "light").collect();
        let head = b.subs.iter().find(|t| t.below().eq(["light"]));
        if let Some((_, e)) = ways.iter().find(|(w, _)| w.len() == 1) {
            let raw = self.raw(e);
            if raw.starts_with('{') && !items(self.text, &e.value).iter().any(|i| i.names().next() == Some("pos")) {
                let more = if items(self.text, &e.value).is_empty() { "" } else { "," };
                self.edits.add(e.value.start + 1, format!(" pos = {HIGH}{more}"));
            }
        } else if ways.iter().any(|(w, _)| w[1] == "pos") {
        } else if let Some(head) = head {
            self.edits.add_lines(self.text, head.line.end, &format!("pos = {HIGH}\n"));
        } else if !ways.is_empty() {
            return format!("light.pos = {HIGH}\n");
        }
        String::new()
    }
    fn entry(&mut self, ways: &Ways, e: &Entry) {
        let old: Way = e.names().map(String::from).collect();
        match ways.to(&old, self.raw(e)) {
            To::Way(new) if new == old => {}
            To::Way(new) => self.edits.put(e.key_span(), keys(&new)),
            _ => {
                let lines = self.lines(ways, &old, e);
                self.edits.put(e.lines.clone(), lines);
            }
        }
    }
    fn lines(&mut self, ways: &Ways, old: &[String], e: &Entry) -> String {
        let indent = &self.text[e.lines.start..e.keys[0].at.start];
        let mut lines = Lines::default();
        self.split(ways, old, self.raw(e), e.lines.start, &mut lines);
        lines.text(indent, e.note(self.text))
    }
    fn split(&mut self, ways: &Ways, old: &[String], raw: &str, at: usize, out: &mut Lines) {
        match ways.to(old, raw) {
            To::Way(new) => out.keys.push((new, raw.into())),
            To::Say(new, raw) => out.keys.push((new, raw)),
            To::Gone => {}
            To::Never(why) => {
                self.told.push((at, why));
                let flat = raw.replace('\n', "\n# ");
                out.notes.push(format!("# {} = {flat}", keys(old)));
            }
            To::Open if !raw.starts_with('{') => out.keys.push((old.to_vec(), raw.into())),
            To::Open => self.open(ways, old, raw, at, out),
        }
    }
    fn open(&mut self, ways: &Ways, old: &[String], raw: &str, at: usize, out: &mut Lines) {
        let parts = items(raw, &(0..raw.len()));
        let inside = |n: &std::ops::Range<usize>| parts.iter().any(|p| p.value.contains(&n.start));
        out.notes.extend(notes(raw).into_iter().filter(|n| !inside(n)).map(|n| raw[n].trim_end().to_string()));
        let way = |p: &Entry| -> Way { old.iter().cloned().chain(p.names().map(String::from)).collect() };
        let whole = old.last().is_some_and(|w| w == "collider");
        let stays = |p: &Entry| {
            let to = ways.to(&way(p), &raw[p.value.clone()]);
            matches!(to, To::Way(w) if w.iter().any(|w| w == "collider"))
        };
        let (keep, go): (Vec<&Entry>, Vec<&Entry>) = parts.iter().partition(|p| whole && stays(*p));
        if whole && !keep.is_empty() {
            let kept: Vec<&str> = keep.iter().map(|p| &raw[p.lines.clone()]).collect();
            let to = ways.to(old, "{}");
            let to = if let To::Way(w) = to { w } else { old.to_vec() };
            out.keys.push((to, format!("{{ {} }}", kept.join(", "))));
        }
        for p in go {
            self.split(ways, &way(p), &raw[p.value.clone()], at, out);
        }
    }
    fn shift(&mut self, ways: &Ways, way: &[String], e: &Entry) {
        let from = above(self.text, e.lines.start);
        let lines = self.lines(ways, way, e);
        self.moved += &self.text[from..e.lines.start];
        self.moved += &lines;
        self.edits.cut(from..e.lines.end);
    }
    fn table(&mut self, ways: &Ways, t: &Table, word: &str) {
        let old: Way = t.below().map(String::from).collect();
        let new = match ways.to(&old, "") {
            To::Way(new) => new,
            _ => {
                let from = above(self.text, t.line.start);
                self.moved += &self.text[from..t.line.start];
                if let Some((_, note)) = self.text[t.line.clone()].split_once('#') {
                    self.moved += &format!("# {}\n", note.trim());
                }
                self.edits.cut(from..t.line.end);
                for e in &t.entries {
                    let way: Way = old.iter().cloned().chain(e.names().map(String::from)).collect();
                    self.shift(ways, &way, e);
                }
                return;
            }
        };
        let all: Way = std::iter::once(word.to_string()).chain(new.iter().cloned()).collect();
        self.edits.put(t.head[0].at.start..t.head[t.head.len() - 1].at.end, keys(&all));
        for e in &t.entries {
            let way: Way = old.iter().cloned().chain(e.names().map(String::from)).collect();
            match ways.to(&way, self.raw(e)) {
                To::Way(to) if to.starts_with(&new) => {
                    let (to, own) = (keys(&to[new.len()..]), keys(&way[old.len()..]));
                    if to != own {
                        self.edits.put(e.key_span(), to);
                    }
                }
                _ => self.shift(ways, &way, e),
            }
        }
    }
    fn left_out(&mut self, e: &Entry, list: Option<&str>) {
        let Some(list) = list else { return self.edits.drop_entry(self.text, e) };
        let own = elements(self.text, &e.value).into_iter().filter_map(|w| plain(&self.text[w]));
        let own: Vec<String> = own.map(|w| quote(&w)).collect();
        if format!("[{}]", own.join(", ")) != list {
            let mut lines = Lines::default();
            let raw = self.raw(e);
            lines.notes = notes(raw).into_iter().map(|n| raw[n].trim_end().to_string()).collect();
            lines.keys.push((vec!["without".into()], list.into()));
            self.edits.put(e.lines.clone(), lines.text("", e.note(self.text)));
        }
    }
    fn without(&mut self, b: &Block, ways: &Ways) -> Option<String> {
        let mut all: Vec<String> = vec![];
        for (t, e) in b.all() {
            self.leave(ways, ways.prefab?, "", &t.way(e), (e.value.clone(), t.line.start), &mut all);
        }
        (!all.is_empty()).then(|| format!("[{}]", all.join(", ")))
    }
    fn leave(
        &mut self,
        ways: &Ways,
        prefab: &str,
        above: &str,
        way: &[String],
        at: (std::ops::Range<usize>, usize),
        all: &mut Vec<String>,
    ) {
        let raw = &self.text[at.0.clone()];
        match way.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            ["without"] => {
                for one in elements(self.text, &at.0) {
                    let Some(old) = plain(&self.text[one]) else { continue };
                    match ways.without(prefab, above, &old) {
                        Some(path) => all.push(quote(&path)),
                        None => {
                            let why = format!("without cannot leave out '{old}' of '{prefab}', it is no object");
                            self.told.push((at.1, why));
                        }
                    }
                }
            }
            ["set", child, _, ..] => {
                if let Some((inner, path)) = ways.copy(prefab, above, child) {
                    self.leave(ways, inner, &path, &way[2..], at, all);
                }
            }
            ["set"] | ["set", _] | [] if raw.starts_with('{') => {
                for i in items(self.text, &at.0) {
                    let way: Way = way.iter().cloned().chain(i.names().map(String::from)).collect();
                    self.leave(ways, prefab, above, &way, (i.value.clone(), at.1), all);
                }
            }
            _ => {}
        }
    }
}
