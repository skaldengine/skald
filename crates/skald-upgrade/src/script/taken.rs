use super::{lex::Code, spawn::fields};
use crate::text::Page;

const CALLS: [&str; 5] = ["start", "enable", "disable", "touched", "listen"];
const KEYS: [&str; 10] =
    ["object", "active", "listen", "start", "enable", "tick", "draw", "touched", "disable", "removed"];

#[derive(Default)]
struct Names<'t> {
    own: Vec<(&'t str, usize)>,
    keys: Vec<(&'t str, usize)>,
}
impl<'t> Names<'t> {
    fn one(&mut self, code: &Code<'t>, name: &'t str, at: usize, value: usize) {
        if name == "keys" && code.word(value) == "{" {
            self.keys.extend(fields(code, value).iter().map(|f| (f.key, f.from)));
        } else {
            self.own.push((name, at));
        }
    }
    fn table(&mut self, code: &Code<'t>, open: usize) {
        fields(code, open).iter().for_each(|f| self.one(code, f.key, f.from, f.value));
    }
}

pub fn taken(page: &mut Page, code: &Code, class: usize) {
    let mut names = Names::default();
    if code.word(class) == "{" {
        names.table(code, class);
    } else if let Some(class) = code.name(class) {
        for i in 0..code.len() {
            if code.is(i, &["local", class, "=", "{"]) {
                names.table(code, i + 3);
            }
            let inside = i > 0 && matches!(code.word(i - 1), "." | ":");
            if inside || code.word(i) != class || !matches!(code.word(i + 1), "." | ":") {
                continue;
            }
            let Some(name) = code.name(i + 2) else { continue };
            let made = i > 0 && code.word(i - 1) == "function" && code.word(i + 3) == "(";
            if made || code.word(i + 3) == "=" {
                names.one(code, name, i + 2, i + 4);
            }
        }
    }
    let Names { own, keys } = names;
    let calls = own.iter().filter(|(n, _)| CALLS.contains(n));
    for (name, at) in calls.chain(keys.iter().filter(|(n, _)| KEYS.contains(n))) {
        let why = format!("every component has its own '{name}' now, give this one another name wherever it is used");
        page.note(code.all[*at].at.start, why);
    }
    for (name, at) in keys.iter().filter(|(n, _)| !KEYS.contains(n) && own.iter().any(|(o, _)| o == n)) {
        let why = format!("'{name}' is a key and a function of this part at once, rename one of them");
        page.note(code.all[*at].at.start, why);
    }
}
