//! Die Textform in Wörter zerlegt.
use anyhow::{Context, Result, bail};

#[derive(Clone, Debug, PartialEq)]
pub enum Token<'a> {
    /// Auch mit Doppelpunkten und Punkten: `xformOp:translate.timeSamples`
    Word(&'a str),
    /// "…"
    Text(String),
    /// @…@
    File(String),
    /// <…>
    Path(String),
    Num(f64),
    Sign(u8),
    End,
}
pub struct Tokens<'a> {
    s: &'a str,
    at: usize,
    held: Option<Token<'a>>,
}
fn letter(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 128
}
impl<'a> Tokens<'a> {
    pub fn new(s: &'a str) -> Self {
        Self { s, at: 0, held: None }
    }
    /// Zeile, in der gerade gelesen wird
    pub fn line(&self) -> usize {
        self.s.as_bytes()[..self.at.min(self.s.len())].iter().filter(|b| **b == b'\n').count() + 1
    }
    pub fn next(&mut self) -> Result<Token<'a>> {
        match self.held.take() {
            Some(t) => Ok(t),
            None => self.read(),
        }
    }
    pub fn peek(&mut self) -> Result<&Token<'a>> {
        let t = self.next()?;
        Ok(&*self.held.insert(t))
    }
    /// Nimmt das Zeichen, wenn es als Nächstes kommt
    pub fn take(&mut self, sign: u8) -> Result<bool> {
        let yes = *self.peek()? == Token::Sign(sign);
        if yes {
            self.held = None;
        }
        Ok(yes)
    }
    pub fn need(&mut self, sign: u8) -> Result<()> {
        match self.next()? {
            Token::Sign(s) if s == sign => Ok(()),
            t => bail!("'{}' is missing before {t:?}", sign as char),
        }
    }
    pub fn word(&mut self) -> Result<&'a str> {
        match self.next()? {
            Token::Word(w) => Ok(w),
            t => bail!("a name is missing before {t:?}"),
        }
    }
    pub fn text(&mut self) -> Result<String> {
        match self.next()? {
            Token::Text(s) => Ok(s),
            t => bail!("a name in quotes is missing before {t:?}"),
        }
    }
    /// Alles, solange es passt
    fn run(&mut self, fits: impl Fn(u8) -> bool) -> &'a str {
        let rest = &self.s[self.at..];
        let n = rest.bytes().position(|b| !fits(b)).unwrap_or(rest.len());
        self.at += n;
        &rest[..n]
    }
    /// Alles bis zu diesem Ende, das selbst wegfällt
    fn until(&mut self, end: &str) -> Result<&'a str> {
        let rest = &self.s[self.at..];
        let n = rest.find(end).with_context(|| format!("the closing {end} is missing"))?;
        self.at += n + end.len();
        Ok(&rest[..n])
    }
    fn read(&mut self) -> Result<Token<'a>> {
        loop {
            self.run(|b| b.is_ascii_whitespace());
            if !self.s[self.at..].starts_with('#') {
                break;
            }
            self.run(|b| b != b'\n');
        }
        let rest = &self.s[self.at..];
        let Some(b) = rest.bytes().next() else { return Ok(Token::End) };
        Ok(match b {
            b'"' | b'\'' => {
                let q = &rest[..1];
                let three = rest.len() > 2 && rest[1..].starts_with(q) && rest[2..].starts_with(q);
                Token::Text(self.quoted(b, if three { 3 } else { 1 })?)
            }
            b'@' => {
                let end = if rest.starts_with("@@@") { "@@@" } else { "@" };
                self.at += end.len();
                Token::File(self.until(end)?.into())
            }
            b'<' => {
                self.at += 1;
                Token::Path(self.until(">")?.into())
            }
            b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'=' | b',' | b';' | b':' => {
                self.at += 1;
                Token::Sign(b)
            }
            b'0'..=b'9' | b'.' | b'-' | b'+' => {
                let n = self.run(|b| b.is_ascii_digit() || b".-+eEinfaN".contains(&b));
                Token::Num(n.parse().with_context(|| format!("'{n}' is not a number"))?)
            }
            _ if letter(b) => Token::Word(self.run(|b| letter(b) || b.is_ascii_digit() || b == b':' || b == b'.')),
            _ => bail!("'{}' does not belong here", rest.chars().next().unwrap_or(' ')),
        })
    }
    /// Text in Anführungszeichen, `n` davon auf jeder Seite
    fn quoted(&mut self, q: u8, n: usize) -> Result<String> {
        self.at += n;
        let mut out = String::new();
        loop {
            out.push_str(self.run(|b| b != q && b != b'\\'));
            let rest = &self.s[self.at..];
            if rest.is_empty() {
                bail!("a text has no closing quote");
            }
            if rest.starts_with('\\') {
                self.at += 1;
                let Some(c) = self.s[self.at..].chars().next() else { continue };
                self.at += c.len_utf8();
                out.push(match c {
                    'n' => '\n',
                    't' => '\t',
                    c => c,
                });
            } else if rest.bytes().take(n).filter(|b| *b == q).count() == n {
                self.at += n;
                return Ok(out);
            } else {
                self.at += 1;
                out.push(q as char);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_kind_of_word() {
        let s = "#usda 1.0\nfloat3[] a:b.connect = (-1.5e-3, .5) # note\n\"\"\"it's \"q\"\\n\"\"\" @a b.png@</X/Y>{0: 'x'} ü";
        let mut t = Tokens::new(s);
        let mut all = vec![];
        loop {
            match t.next().unwrap() {
                Token::End => break,
                x => all.push(x),
            }
        }
        let sign = |c: char| Token::Sign(c as u8);
        let text = |s: &str| Token::Text(s.into());
        let want = [
            vec![Token::Word("float3"), sign('['), sign(']'), Token::Word("a:b.connect"), sign('='), sign('(')],
            vec![Token::Num(-0.0015), sign(','), Token::Num(0.5), sign(')'), text("it's \"q\"\n")],
            vec![Token::File("a b.png".into()), Token::Path("/X/Y".into()), sign('{'), Token::Num(0.0), sign(':')],
            vec![text("x"), sign('}'), Token::Word("ü")],
        ];
        assert_eq!((all, t.line()), (want.concat(), 3));
        for bad in ["\"open", "@open", "<open", "1-2", "%"] {
            assert!(Tokens::new(bad).next().is_err(), "{bad}");
        }
    }
}
