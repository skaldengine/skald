struct Scan<'t> {
    c: Vec<char>,
    at: usize,
    out: &'t mut Vec<String>,
}
impl Scan<'_> {
    fn peek(&self) -> Option<char> {
        self.c.get(self.at).copied()
    }
    fn parts(&mut self, deep: usize) -> Result<(), String> {
        while let Some(c) = self.peek() {
            let double = self.c.get(self.at + 1) == Some(&c);
            match c {
                '{' if double => self.at += 2,
                '}' if double && deep == 0 => self.at += 2,
                '}' if deep == 0 => return Err("has a '}' too many, write '}}' for the sign itself".into()),
                '}' => return Ok(()),
                '{' => self.placeholder(deep)?,
                _ => self.at += 1,
            }
        }
        if deep == 0 { Ok(()) } else { Err("lacks a '}'".into()) }
    }
    fn space(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }
    fn word(&mut self) -> String {
        self.space();
        let from = self.at;
        while self.peek().is_some_and(|c| c.is_alphanumeric() || "_-.=".contains(c)) {
            self.at += 1;
        }
        let word = self.c[from..self.at].iter().collect();
        self.space();
        word
    }
    fn expect(&mut self, c: char) -> Result<(), String> {
        if self.peek() != Some(c) {
            return Err(format!("needs a '{c}' at character {}", self.at + 1));
        }
        self.at += 1;
        Ok(())
    }
    fn placeholder(&mut self, deep: usize) -> Result<(), String> {
        self.at += 1;
        let name = self.word();
        if name.is_empty() {
            return Err("has a '{' without a name after it, write '{{' for the sign itself".into());
        }
        if !is_name(&name) {
            return Err(format!("names {{{name}}}, and a name has only letters, digits and _"));
        }
        self.out.push(name);
        match self.peek() {
            None => return Err("lacks a '}'".into()),
            Some('}') => {
                self.at += 1;
                return Ok(());
            }
            _ => self.expect(',')?,
        }
        match self.word().as_str() {
            "number" => return self.expect('}'),
            "plural" | "selectordinal" | "select" => self.expect(',')?,
            other => {
                return Err(format!("uses '{other}', and there are only number, plural, selectordinal and select"));
            }
        }
        let mut rest = false;
        loop {
            let case = self.word();
            if case.is_empty() {
                break;
            }
            rest |= case == "other";
            self.expect('{')?;
            self.parts(deep + 1)?;
            self.expect('}')?;
        }
        if !rest {
            return Err("needs the case 'other'".into());
        }
        self.expect('}')
    }
}
fn is_name(t: &str) -> bool {
    let first = t.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    first && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
pub fn names(text: &str) -> Result<Vec<String>, String> {
    let mut out = vec![];
    Scan { c: text.chars().collect(), at: 0, out: &mut out }.parts(0)?;
    Ok(out)
}
pub fn whole(text: &str) -> Option<&str> {
    text.strip_prefix('{')?.strip_suffix('}').filter(|t| is_name(t))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_found_in_every_case() {
        assert_eq!(names("{a} of {b, number} {{c}}").unwrap(), ["a", "b"]);
        assert_eq!(names("{n, plural, one {# {x}} other {{y}s}}").unwrap(), ["n", "x", "y"]);
        assert_eq!((whole("{poor}"), whole("{a} b"), whole("poor")), (Some("poor"), None, None));
    }
    #[test]
    fn mistakes_are_named() {
        let bad = |t: &str, part: &str| assert!(names(t).unwrap_err().contains(part), "{t}: {:?}", names(t));
        bad("{ }", "without a name");
        bad("{a", "'}'");
        bad("a}", "too many");
        bad("{coins * 2}", "','");
        bad("{user.name}", "only letters");
        bad("{n, plural, one {a}}", "other");
        bad("{n, plurale, other {a}}", "plurale");
    }
}
