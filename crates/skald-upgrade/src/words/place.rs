use crate::script::{Code, Sort};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place<'t> {
    Compared(&'t str),
    Given(&'t str),
    Called(&'t str, &'t str, usize),
    Listed(&'t str),
    Other,
}

pub struct Script<'t> {
    pub code: Code<'t>,
    opener: Vec<usize>,
}
impl<'t> Script<'t> {
    pub fn read(text: &'t str) -> Self {
        let code = Code::read(text);
        let mut opener = vec![usize::MAX; code.len()];
        for (i, token) in code.all.iter().enumerate().filter(|(i, t)| t.pair > *i) {
            opener[token.pair] = i;
        }
        Self { code, opener }
    }
    pub fn place(&self, i: usize) -> Place<'t> {
        let code = &self.code;
        if i > 1 && matches!(code.word(i - 1), "==" | "~=") {
            return Place::Compared(self.key(i - 2));
        }
        if matches!(code.word(i + 1), "==" | "~=") {
            return Place::Compared(self.last(i + 2));
        }
        let (mut at, mut commas) = (i, 0);
        while at > 0 {
            at -= 1;
            if self.opener[at] != usize::MAX {
                at = self.opener[at];
                continue;
            }
            match code.word(at) {
                "," | ";" => commas += 1,
                "=" if commas == 0 && at > 0 => return Place::Given(self.key(at - 1)),
                "(" if at > 0 && self.calls(at - 1) => {
                    let object = if at > 2 && matches!(code.word(at - 2), ":" | ".") { code.word(at - 3) } else { "" };
                    return Place::Called(object, code.word(at - 1), commas);
                }
                "{" => {
                    return match self.place(at) {
                        Place::Given(key) => Place::Listed(key),
                        _ => Place::Other,
                    };
                }
                "[" | "local" | "return" | "function" | "do" | "for" | "while" | "repeat" => return Place::Other,
                _ => {}
            }
        }
        Place::Other
    }
    fn calls(&self, i: usize) -> bool {
        let word = self.code.word(i);
        let joins =
            matches!(word, "and" | "or" | "not" | "if" | "then" | "else" | "elseif" | "return" | "in" | "until");
        self.code.all[i].sort == Sort::Name && !joins
    }
    fn key(&self, i: usize) -> &'t str {
        let code = &self.code;
        if code.word(i) == "]" && i > 1 { code.string(i - 1).unwrap_or("") } else { code.name(i).unwrap_or("") }
    }
    fn last(&self, mut i: usize) -> &'t str {
        while matches!(self.code.word(i + 1), "." | ":") {
            i += 2;
        }
        self.code.name(i).unwrap_or("")
    }
    pub fn beside(&self, i: usize, word: &str) -> bool {
        let code = &self.code;
        let start = code.text[..code.all[i].at.start].rfind('\n').map_or(0, |n| n + 1);
        (0..i).rev().take_while(|k| code.all[*k].at.start >= start).any(|k| code.word(k) == word)
    }
    pub fn required(&self, module: &str) -> Vec<&'t str> {
        let code = &self.code;
        let loads = |i: usize| code.string(i) == Some(module) && i > 0;
        (0..code.len()).filter(|i| loads(*i)).filter_map(|i| self.receives(i)).collect()
    }
    fn receives(&self, i: usize) -> Option<&'t str> {
        let code = &self.code;
        let mut at = if code.word(i - 1) == "(" { i.checked_sub(2)? } else { i - 1 };
        if code.word(at) != "require" {
            return None;
        }
        let mut nr = 0;
        while code.word(at) != "=" {
            at = at.checked_sub(1)?;
            match code.word(at) {
                "," => nr += 1,
                "local" | "return" | "{" | "(" => return None,
                _ if self.opener[at] != usize::MAX => at = self.opener[at],
                _ => {}
            }
        }
        let mut names = vec![];
        while let Some(name) = at.checked_sub(1).and_then(|k| code.name(k)) {
            names.push(name);
            at -= 1;
            if at == 0 || code.word(at - 1) != "," {
                break;
            }
            at -= 1;
        }
        names.iter().rev().nth(nr).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_knows_what_it_is_for() {
        let place = |text: &str| {
            let script = Script::read(text);
            let i = (0..script.code.len()).find(|i| script.code.string(*i) == Some("x")).unwrap();
            format!("{:?}", script.place(i))
        };
        for (text, is) in [
            ("f.state = \"x\"", "Given(\"state\")"),
            ("a(1) b.c = if f(1, 2) then \"y\" else \"x\"", "Given(\"c\")"),
            ("t = { a = 1, [\"until\"] = \"x\" }", "Given(\"until\")"),
            ("if ev.name == \"x\" then end", "Compared(\"name\")"),
            ("if \"x\" ~= f.state then end", "Compared(\"state\")"),
            ("fx:burst(\"x\", 1)", "Called(\"fx\", \"burst\", 0)"),
            ("a.b:action({ 1 }, \"x\")", "Called(\"b\", \"action\", 1)"),
            ("play((a or \"x\"))", "Called(\"\", \"play\", 0)"),
            ("t = { fx = { \"y\", \"x\" } }", "Listed(\"fx\")"),
            ("local a, b = 1, \"x\"", "Other"),
            ("return \"x\"", "Other"),
            ("t[\"x\"] = 1", "Other"),
        ] {
            assert_eq!(place(text), is, "{text}");
        }
    }
    #[test]
    fn the_name_of_a_module_is_found() {
        let names = |text: &str| Script::read(text).required("m").join(" ");
        assert_eq!(names("local c = require(\"m\")"), "c");
        assert_eq!(names("local a, b, c = require(\"a\"), require \"m\", f(1, 2)"), "b");
        assert_eq!(names("print(\"m\") f(require(\"m\"))"), "");
    }
}
