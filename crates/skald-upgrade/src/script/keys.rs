use super::{lex::Code, spawn::fields};
use crate::{
    keys::{inner, newer},
    text::{Edits, Page},
};
use anyhow::Result;

pub(super) const ENGINE: [&str; 15] = [
    "bounce",
    "checkpoint",
    "clip",
    "door",
    "health",
    "hurt",
    "mind",
    "mover",
    "offer",
    "pickup",
    "spawn",
    "spin",
    "switch",
    "trigger",
    "use",
];
const MOVER: [&str; 10] = ["path", "speed", "secs", "wait", "loop", "soft", "needs", "any", "start", "face"];
const CLIP: [&str; 11] = ["file", "track", "clip", "play", "speed", "start", "wait", "use", "near", "needs", "any"];
const OPEN: &str = "these values are put together elsewhere: start of mover and clip is called begin now, play of clip \
    is called mode";
const WHOLE: &str = "a component of the engine has no o any more, its keys are on the component itself";

pub fn keys(page: &mut Page, own: &[String]) -> Result<()> {
    let text = page.text.clone();
    let code = Code::read(&text);
    let mut k = Keys { code: &code, edits: Edits::default(), told: vec![], done: vec![] };
    let known = |part: &&str| ENGINE.contains(part) && !own.iter().any(|o| o == part);
    for i in 0..code.len() {
        let Some(part) = code.string(i).or(code.name(i)).filter(known) else { continue };
        if i > 2 && code.is(i - 3, &[":", "get", "(", "_", ")"]) {
            k.got(i, part);
        } else if matches!(part, "mover" | "clip") {
            k.given(i, part);
        }
    }
    let Keys { edits, told, .. } = k;
    told.into_iter().for_each(|(i, why)| page.note(code.all[i].at.start, why));
    page.apply(edits)
}

struct Keys<'t> {
    code: &'t Code<'t>,
    edits: Edits,
    told: Vec<(usize, &'static str)>,
    done: Vec<usize>,
}
impl Keys<'_> {
    fn rename(&mut self, i: usize, part: &str) {
        let quoted = self.code.string(i);
        let Some(new) = newer(part, quoted.unwrap_or(self.code.word(i))) else { return };
        if !self.done.contains(&i) {
            self.done.push(i);
            let new = if quoted.is_some() { format!("\"{new}\"") } else { new.into() };
            self.edits.put(self.code.all[i].at.clone(), new);
        }
    }
    fn given(&mut self, i: usize, part: &str) {
        let code = self.code;
        let before = code.word(i.wrapping_sub(1));
        let selfs = before == "." && i > 1 && code.word(i - 2) == "self";
        let added = i > 2 && code.string(i).is_some() && code.is(i - 3, &[":", "add", "("]);
        let value = match (before, code.word(i + 1)) {
            ("(", ",") if added => i + 2,
            ("[", "]") if code.word(i + 2) == "=" => i + 3,
            ("{" | "," | ";" | ".", "=") if code.string(i).is_none() => i + 2,
            _ => return,
        };
        if selfs {
            return;
        }
        if code.word(value) == "{" {
            self.table(value, part);
            return;
        }
        let end = matches!(code.word(value + 1), "," | ";" | "}" | ")");
        let name = code.name(value).filter(|_| end);
        let made = name.and_then(|n| (0..i).rev().find(|k| code.is(*k, &["local", n, "=", "{"])));
        match (name, made) {
            (Some(name), Some(made)) if self.table(made + 3, part) => {
                for k in made + 4..code.len() {
                    if code.is(k, &[name, "."]) && !matches!(code.word(k - 1), "." | ":") {
                        self.rename(k + 2, part);
                    }
                }
            }
            _ if added => self.told.push((value, OPEN)),
            _ => {}
        }
    }
    fn table(&mut self, open: usize, part: &str) -> bool {
        let code = self.code;
        let all = fields(code, open);
        let keys: &[&str] = if part == "clip" { &CLIP } else { &MOVER };
        let fits = all.len() == code.parts(open).len() && all.iter().all(|f| keys.contains(&f.key));
        if fits {
            all.iter().for_each(|f| self.rename(f.from + usize::from(code.word(f.from) == "["), part));
        }
        fits
    }
    fn got(&mut self, i: usize, part: &str) {
        let code = self.code;
        self.option(i + 2, part);
        let Some(at) = (0..i - 3).rev().find(|k| code.is(*k, &["local", "_", "="])) else { return };
        let mut k = at + 4;
        while k < i - 3 {
            match code.word(k) {
                "." | ":" => k += 2,
                "(" | "[" | "{" => k = code.after(k),
                _ => return,
            }
        }
        if k != i - 3 || matches!(code.word(i + 2), "." | ":") {
            return;
        }
        let name = code.word(at + 1);
        for k in i + 2..code.block_end(at) {
            if code.is(k, &["local", name, "="]) {
                break;
            }
            if code.word(k) == name && !matches!(code.word(k - 1), "." | ":") {
                self.option(k + 1, part);
            }
        }
    }
    fn option(&mut self, dot: usize, part: &str) {
        let code = self.code;
        if !code.is(dot, &[".", "o"]) {
            let new = code.name(dot + 1).filter(|_| code.word(dot) == ".").and_then(|name| inner(part, name));
            if let Some(new) = new.filter(|_| !self.done.contains(&dot)) {
                self.done.push(dot);
                self.edits.put(code.all[dot + 1].at.clone(), new);
            }
            return;
        }
        if code.word(dot + 2) == "." {
            if !self.done.contains(&dot) {
                self.done.push(dot);
                self.edits.cut(code.span(dot, dot + 2));
            }
            self.rename(dot + 3, part);
        } else {
            self.told.push((dot, WHOLE));
        }
    }
}
