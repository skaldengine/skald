use crate::text::Span;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Name,
    Text,
    Number,
    Sign,
}
#[derive(Clone, Debug)]
pub struct Token {
    pub sort: Sort,
    pub at: Span,
    pub pair: usize,
}

pub struct Code<'t> {
    pub text: &'t str,
    pub all: Vec<Token>,
}
impl<'t> Code<'t> {
    pub fn read(text: &'t str) -> Self {
        let mut code = Self { text, all: tokens(text) };
        code.pair_up();
        code
    }
    pub fn len(&self) -> usize {
        self.all.len()
    }
    pub fn word(&self, i: usize) -> &'t str {
        self.all.get(i).map_or("", |t| &self.text[t.at.clone()])
    }
    pub fn is(&self, i: usize, words: &[&str]) -> bool {
        words.iter().enumerate().all(|(k, w)| *w == "_" || self.word(i + k) == *w)
    }
    pub fn name(&self, i: usize) -> Option<&'t str> {
        self.all.get(i).filter(|t| t.sort == Sort::Name).map(|_| self.word(i))
    }
    pub fn string(&self, i: usize) -> Option<&'t str> {
        let word = self.all.get(i).filter(|t| t.sort == Sort::Text).map(|_| self.word(i))?;
        let inner = word.strip_prefix(['"', '\''])?.strip_suffix(['"', '\''])?;
        (!inner.contains('\\')).then_some(inner)
    }
    pub fn after(&self, i: usize) -> usize {
        let pair = self.all[i].pair;
        if pair > i { pair + 1 } else { i + 1 }
    }
    pub fn block_end(&self, at: usize) -> usize {
        self.all[..at].iter().map(|t| t.pair).filter(|end| *end > at).min().unwrap_or(self.len())
    }
    pub fn parts(&self, open: usize) -> Vec<(usize, usize)> {
        let end = self.all[open].pair;
        let (mut all, mut from, mut i) = (vec![], open + 1, open + 1);
        while i < end {
            if matches!(self.word(i), "," | ";") {
                all.push((from, i));
                from = i + 1;
                i += 1;
            } else {
                i = self.after(i);
            }
        }
        if from < end {
            all.push((from, end));
        }
        all
    }
    pub fn span(&self, from: usize, to: usize) -> Span {
        self.all[from].at.start..self.all[to - 1].at.end
    }
    fn pair_up(&mut self) {
        let mut open: Vec<(usize, &str)> = vec![];
        let mut choice = vec![false; self.all.len()];
        for i in 0..self.all.len() {
            let word = self.word(i);
            let field = self.all[i].sort == Sort::Name && i > 0 && matches!(self.word(i - 1), "." | ":");
            if self.all[i].sort == Sort::Text || field {
                continue;
            }
            let close = |all: &mut Vec<Token>, open: &mut Vec<(usize, &str)>| {
                if let Some((from, _)) = open.pop() {
                    all[from].pair = i;
                }
            };
            match word {
                "(" | "[" | "{" | "do" | "repeat" | "function" => open.push((i, word)),
                "if" => {
                    let chosen = i > 0 && self.chooses(i - 1, &choice);
                    open.push((i, if chosen { "choice" } else { "if" }));
                }
                "then" | "elseif" => choice[i] = open.last().is_some_and(|o| o.1 == "choice"),
                "else" => {
                    choice[i] = open.last().is_some_and(|o| o.1 == "choice");
                    if choice[i] {
                        open.pop();
                    }
                }
                ")" | "]" | "}" | "end" | "until" => close(&mut self.all, &mut open),
                _ => {}
            }
        }
    }
    fn chooses(&self, before: usize, choice: &[bool]) -> bool {
        let word = self.word(before);
        match self.all[before].sort {
            Sort::Text | Sort::Number => false,
            Sort::Name if matches!(word, "then" | "else") => choice[before],
            Sort::Name => matches!(word, "return" | "and" | "or" | "not" | "in" | "elseif" | "if" | "while" | "until"),
            Sort::Sign => !matches!(word, ")" | "]" | "}" | ";"),
        }
    }
}

pub fn strings(text: &str) -> Vec<String> {
    let code = Code::read(text);
    let looked_up = |i: usize| i > 1 && code.is(i - 2, &["find", "("]);
    (0..code.len()).filter(|i| !looked_up(*i)).filter_map(|i| code.string(i)).map(Into::into).collect()
}

pub fn comments(text: &str) -> Vec<Span> {
    let mut all = vec![];
    walk(text, &mut |sort, at| {
        if sort.is_none() {
            all.push(at);
        }
    });
    all
}
fn tokens(text: &str) -> Vec<Token> {
    let mut all = vec![];
    walk(text, &mut |sort, at| all.extend(sort.map(|sort| Token { sort, at, pair: 0 })));
    all
}
fn walk(text: &str, found: &mut dyn FnMut(Option<Sort>, Span)) {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let while_ = |from: usize, f: &dyn Fn(u8) -> bool| from + b[from..].iter().take_while(|c| f(**c)).count();
        let sort = match b[i] {
            c if c.is_ascii_whitespace() => {
                i += 1;
                continue;
            }
            b'-' if b.get(i + 1) == Some(&b'-') => {
                i = long(text, i + 2).unwrap_or_else(|| text[i..].find('\n').map_or(b.len(), |n| i + n));
                None
            }
            b'"' | b'\'' => {
                i = short(b, i);
                Some(Sort::Text)
            }
            b'`' => {
                i = mixed(b, i);
                Some(Sort::Text)
            }
            b'[' if long(text, i).is_some() => {
                i = long(text, i).unwrap_or(b.len());
                Some(Sort::Text)
            }
            c if c.is_ascii_digit() || (c == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit)) => {
                i = while_(i, &|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_'));
                Some(Sort::Number)
            }
            c if c.is_ascii_alphabetic() || c == b'_' || c >= 128 => {
                i = while_(i, &|c| c.is_ascii_alphanumeric() || c == b'_' || c >= 128);
                Some(Sort::Name)
            }
            _ => {
                let signs =
                    ["...", "..=", "//=", "..", "::", "->", "==", "~=", "<=", ">=", "+=", "-=", "*=", "/=", "//"];
                let more = signs.iter().chain(&["%=", "^="]).find(|s| b[i..].starts_with(s.as_bytes()));
                i += more.map_or(1, |s| s.len());
                Some(Sort::Sign)
            }
        };
        i = i.min(b.len());
        found(sort, start..i);
    }
}
fn long(text: &str, at: usize) -> Option<usize> {
    let rest = text.get(at..)?.strip_prefix('[')?;
    let level = rest.bytes().take_while(|c| *c == b'=').count();
    rest[level..].strip_prefix('[')?;
    let end = format!("]{}]", "=".repeat(level));
    Some(text[at..].find(&end).map_or(text.len(), |n| at + n + end.len()))
}
fn short(b: &[u8], at: usize) -> usize {
    let mut i = at + 1;
    while i < b.len() && b[i] != b[at] && b[i] != b'\n' {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    i + 1
}
fn mixed(b: &[u8], at: usize) -> usize {
    let (mut i, mut depth) = (at + 1, 0);
    while i < b.len() {
        match b[i] {
            b'\\' if depth == 0 => i += 2,
            b'`' if depth == 0 => return i + 1,
            b'`' => i = mixed(b, i),
            b'"' | b'\'' if depth > 0 => i = short(b, i),
            b'{' => (i, depth) = (i + 1, depth + 1),
            b'}' if depth > 0 => (i, depth) = (i + 1, depth - 1),
            _ => i += 1,
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_and_choices_find_their_ends() {
        let text = "f({ run = function() local a, b = if x then 1 else 2, 3 if a then b() end end, k = `a{ {1} }\"` })";
        let code = Code::read(text);
        let open = (0..code.len()).find(|i| code.word(*i) == "{").unwrap();
        let parts = code.parts(open);
        assert_eq!(parts.len(), 2);
        assert_eq!(&text[code.span(parts[1].0, parts[1].1)], "k = `a{ {1} }\"`");
        assert_eq!(code.word(code.all[1].pair), ")");
    }
    #[test]
    fn comments_and_long_texts_are_no_code() {
        let text = "--[[ a\n{ ]] local s = [==[ ]] -- no ]==] -- yes\nx = 'it\\'s' .. 1.5e3";
        assert_eq!(comments(text).len(), 2);
        let code = Code::read(text);
        let words: Vec<&str> = (0..code.len()).map(|i| code.word(i)).collect();
        assert_eq!(words, ["local", "s", "=", "[==[ ]] -- no ]==]", "x", "=", "'it\\'s'", "..", "1.5e3"]);
        for text in ["", "`", "\"", "[[", "--[[", "end end", "{", "`{`{", "é"] {
            Code::read(text);
        }
    }
}
