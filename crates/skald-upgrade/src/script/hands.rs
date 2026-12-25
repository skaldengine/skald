use super::{
    lex::{Code, Sort},
    spawn::fields,
};
use crate::{
    hands::hand,
    text::{Edits, Page},
};
use anyhow::Result;

const OPEN: &str = "the name of this hand or bone is only known while the game runs: hand_r and hand_l mean the grip \
    of the hand now, write bone:hand_r or bone:hand_l where the bone was meant";

pub fn hands(page: &mut Page) -> Result<()> {
    let text = page.text.clone();
    let code = Code::read(&text);
    let mut h = Hands { code: &code, edits: Edits::default(), open: vec![] };
    for i in 0..code.len() {
        if code.word(i) == "{" {
            h.spot(i);
        } else if code.name(i) == Some("attach") && i > 0 && !defined(&code, i) {
            h.attach(i);
        }
    }
    let Hands { edits, open, .. } = h;
    open.into_iter().for_each(|i| page.note(code.all[i].at.start, OPEN));
    page.apply(edits)
}

fn defined(code: &Code, i: usize) -> bool {
    let mut i = i;
    while i > 1 && matches!(code.word(i - 1), "." | ":") {
        i -= 2;
    }
    i > 0 && code.word(i - 1) == "function"
}

struct Hands<'t> {
    code: &'t Code<'t>,
    edits: Edits,
    open: Vec<usize>,
}
impl Hands<'_> {
    fn attach(&mut self, i: usize) {
        let code = self.code;
        if code.word(i - 1) == ":" && code.word(i + 1) == "(" {
            if let Some((from, end)) = code.parts(i + 1).get(1) {
                self.place(*from, *end);
            }
        } else if code.word(i - 1) == "." {
            let start = code.all[i].at.start;
            let line = code.text[start..].find('\n').map_or(code.text.len(), |n| start + n);
            let near = (i..code.len()).take_while(|k| code.all[*k].at.start < line);
            if near.filter_map(|k| code.string(k)).any(|s| matches!(s, "hand_r" | "hand_l")) {
                self.open.push(i);
            }
        }
    }
    fn spot(&mut self, open: usize) {
        let fields = fields(self.code, open);
        let has = |key: &str| fields.iter().any(|f| f.key == key);
        if let Some(bone) = fields.iter().find(|f| f.key == "bone").filter(|_| has("kind") && has("tool")) {
            self.place(bone.value, bone.end);
        }
    }
    fn place(&mut self, from: usize, end: usize) {
        let (mut start, mut asks, mut i) = (from, false, from);
        while i < end {
            let word = joint(self.code, i);
            if word.is_empty() {
                i = self.code.after(i);
                continue;
            }
            if word == "then" {
                (start, asks) = (i + 1, false);
            } else if !asks {
                if word != "and" {
                    self.value(start, i);
                }
                (start, asks) = (i + 1, matches!(word, "if" | "elseif"));
            }
            i += 1;
        }
        self.value(start, end);
    }
    fn value(&mut self, from: usize, end: usize) {
        let code = self.code;
        if from >= end || (end == from + 1 && code.word(from) == "nil") {
            return;
        }
        if code.word(from) == "(" && code.after(from) == end {
            return self.place(from + 1, end - 1);
        }
        let Some(old) = code.string(from).filter(|_| end == from + 1) else {
            return self.open.push(from);
        };
        if let Some(new) = hand(old) {
            let at = code.all[from].at.clone();
            self.edits.put(at.start + 1..at.end - 1, new);
        }
    }
}
fn joint<'t>(code: &Code<'t>, i: usize) -> &'t str {
    let word = code.word(i);
    let joins = code.all[i].sort == Sort::Name && matches!(word, "if" | "elseif" | "then" | "else" | "or" | "and");
    if joins { word } else { "" }
}
