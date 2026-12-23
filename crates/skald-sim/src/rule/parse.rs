//! Formeln lesen: Text → Baum. Die Schreibweise ist die von Luau, nur ohne Anweisungen.
use anyhow::{Result, bail};

#[derive(Clone, Debug, PartialEq)]
pub enum Ex {
    Num(f32),
    Name(String),
    /// `home.warmth`
    Field(Box<Node>, String),
    Call(String, Vec<Node>),
    Not(Box<Node>),
    Minus(Box<Node>),
    Bin(Bin, Box<Node>, Box<Node>),
    If(Box<Node>, Box<Node>, Box<Node>),
}
/// Mit der Stelle im Text, für Fehlermeldungen
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub ex: Ex,
    pub at: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bin {
    Or,
    And,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
}
impl Bin {
    /// Bindung, stärker = größer
    fn rank(self) -> u8 {
        match self {
            Bin::Or => 1,
            Bin::And => 2,
            Bin::Lt | Bin::Le | Bin::Gt | Bin::Ge | Bin::Eq | Bin::Ne => 3,
            Bin::Add | Bin::Sub => 4,
            Bin::Mul | Bin::Div | Bin::Mod => 5,
            Bin::Pow => 7,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f32),
    Word(String),
    Sign(&'static str),
}
const SIGNS: [&str; 19] =
    ["<=", ">=", "==", "~=", "!=", "<", ">", "+", "-", "*", "/", "%", "^", "(", ")", ",", ".", "=", "#"];

fn lex(s: &str) -> Result<Vec<(Tok, usize)>> {
    let (b, mut i, mut out) = (s.as_bytes(), 0, vec![]);
    while i < b.len() {
        let from = i;
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || c == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.' || b[i] == b'e' && i > from) {
                i += if b[i] == b'e' && matches!(b.get(i + 1), Some(b'-' | b'+')) { 2 } else { 1 };
            }
            let Ok(v) = s[from..i].parse() else {
                bail!("column {}: '{}' is not a number", from + 1, &s[from..i]);
            };
            out.push((Tok::Num(v), from));
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push((Tok::Word(s[from..i].into()), from));
        } else if let Some(t) = SIGNS.iter().find(|t| s[i..].starts_with(**t)) {
            i += t.len();
            out.push((Tok::Sign(if *t == "!=" { "~=" } else { t }), from));
        } else {
            bail!("column {}: '{}' does not belong into a formula", i + 1, s[i..].chars().next().unwrap_or(' '));
        }
    }
    Ok(out)
}

struct Reader<'a> {
    text: &'a str,
    toks: Vec<(Tok, usize)>,
    i: usize,
    deep: usize,
}
pub fn parse(text: &str) -> Result<Node> {
    let mut r = Reader { text, toks: lex(text)?, i: 0, deep: 0 };
    let n = r.expr(0)?;
    if let Some((t, at)) = r.toks.get(r.i) {
        match t {
            Tok::Sign("=") => bail!("column {}: a comparison is written with ==", at + 1),
            _ => bail!("column {}: something is missing between the parts of '{text}'", at + 1),
        }
    }
    Ok(n)
}
impl Reader<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.i).map(|t| &t.0)
    }
    fn at(&self) -> usize {
        self.toks.get(self.i).map_or(self.text.len(), |t| t.1)
    }
    fn take(&mut self, sign: &str) -> bool {
        let hit = matches!(self.peek(), Some(Tok::Sign(s)) if *s == sign);
        self.i += hit as usize;
        hit
    }
    fn word(&mut self, w: &str) -> bool {
        let hit = matches!(self.peek(), Some(Tok::Word(s)) if s == w);
        self.i += hit as usize;
        hit
    }
    fn need(&mut self, sign: &str) -> Result<()> {
        let at = self.at();
        if !self.take(sign) {
            bail!("column {}: '{sign}' is missing in '{}'", at + 1, self.text);
        }
        Ok(())
    }
    fn operator(&self) -> Option<Bin> {
        Some(match self.peek()? {
            Tok::Word(w) if w == "or" => Bin::Or,
            Tok::Word(w) if w == "and" => Bin::And,
            Tok::Sign(s) => match *s {
                "<" => Bin::Lt,
                "<=" => Bin::Le,
                ">" => Bin::Gt,
                ">=" => Bin::Ge,
                "==" => Bin::Eq,
                "~=" => Bin::Ne,
                "+" => Bin::Add,
                "-" => Bin::Sub,
                "*" => Bin::Mul,
                "/" => Bin::Div,
                "%" => Bin::Mod,
                "^" => Bin::Pow,
                _ => return None,
            },
            _ => return None,
        })
    }
    fn expr(&mut self, least: u8) -> Result<Node> {
        self.deep += 1;
        if self.deep > 100 {
            bail!("the formula '{}' is nested too deeply", self.text);
        }
        let mut a = self.unary()?;
        while let Some(o) = self.operator().filter(|o| o.rank() > least) {
            let at = self.at();
            self.i += 1;
            // Hoch bindet nach rechts, alles andere nach links
            let b = self.expr(if o == Bin::Pow { o.rank() - 1 } else { o.rank() })?;
            a = Node { ex: Ex::Bin(o, Box::new(a), Box::new(b)), at };
        }
        self.deep -= 1;
        Ok(a)
    }
    fn unary(&mut self) -> Result<Node> {
        let at = self.at();
        // Stärker als mal, schwächer als hoch
        if self.take("-") {
            return Ok(match self.expr(6)? {
                Node { ex: Ex::Num(v), .. } => Node { ex: Ex::Num(-v), at },
                n => Node { ex: Ex::Minus(Box::new(n)), at },
            });
        }
        if self.word("not") {
            return Ok(Node { ex: Ex::Not(Box::new(self.expr(6)?)), at });
        }
        if self.word("if") {
            let c = self.expr(0)?;
            self.keyword("then")?;
            let a = self.expr(0)?;
            self.keyword("else")?;
            let b = self.expr(0)?;
            return Ok(Node { ex: Ex::If(Box::new(c), Box::new(a), Box::new(b)), at });
        }
        let mut n = self.atom()?;
        while self.take(".") {
            let at = self.at();
            let Some(Tok::Word(w)) = self.peek().cloned() else {
                bail!("column {}: a field name is missing after the dot", at + 1);
            };
            self.i += 1;
            n = Node { ex: Ex::Field(Box::new(n), w), at };
        }
        Ok(n)
    }
    fn keyword(&mut self, w: &str) -> Result<()> {
        let at = self.at();
        if !self.word(w) {
            bail!("column {}: '{w}' is missing. A choice is written: if a > 1 then 2 else 3", at + 1);
        }
        Ok(())
    }
    fn atom(&mut self) -> Result<Node> {
        let at = self.at();
        if self.take("(") {
            let n = self.expr(0)?;
            self.need(")")?;
            return Ok(n);
        }
        let ex = match self.peek().cloned() {
            Some(Tok::Num(v)) => Ex::Num(v),
            Some(Tok::Word(w)) if w == "true" => Ex::Num(1.0),
            Some(Tok::Word(w)) if w == "false" => Ex::Num(0.0),
            Some(Tok::Word(w)) if ["and", "or", "then", "else"].contains(&&w[..]) => {
                bail!("column {}: something is missing before '{w}'", at + 1)
            }
            Some(Tok::Word(w)) => {
                self.i += 1;
                if !self.take("(") {
                    return Ok(Node { ex: Ex::Name(w), at });
                }
                let mut args = vec![];
                while !self.take(")") {
                    if !args.is_empty() {
                        self.need(",")?;
                    }
                    args.push(self.expr(0)?);
                }
                return Ok(Node { ex: Ex::Call(w, args), at });
            }
            _ => bail!("column {}: a number or a name is missing in '{}'", at + 1, self.text),
        };
        self.i += 1;
        Ok(Node { ex, at })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn show(n: &Node) -> String {
        match &n.ex {
            Ex::Num(v) => format!("{v}"),
            Ex::Name(s) => s.clone(),
            Ex::Field(a, f) => format!("{}.{f}", show(a)),
            Ex::Call(f, a) => format!("{f}({})", a.iter().map(show).collect::<Vec<_>>().join(",")),
            Ex::Not(a) => format!("!{}", show(a)),
            Ex::Minus(a) => format!("-{}", show(a)),
            Ex::Bin(o, a, b) => format!("({} {o:?} {})", show(a), show(b)),
            Ex::If(c, a, b) => format!("[{}?{}:{}]", show(c), show(a), show(b)),
        }
    }
    #[test]
    fn order_of_operations() {
        for (s, want) in [
            ("1 + 2 * 3 - x", "((1 Add (2 Mul 3)) Sub x)"),
            ("-a ^ 2 ^ 3", "-(a Pow (2 Pow 3))"),
            ("-a * b", "(-a Mul b)"),
            ("not a and b or c", "((!a And b) Or c)"),
            ("a - b - c", "((a Sub b) Sub c)"),
            ("home.heat > .5e-1", "(home.heat Gt 0.05)"),
            ("if a > 1 then min(a, 2) else -3", "[(a Gt 1)?min(a,2):-3]"),
        ] {
            assert_eq!(show(&parse(s).unwrap()), want, "{s}");
        }
    }
    #[test]
    fn errors_name_the_place() {
        for (s, part) in [
            ("1 +", "column 4"),
            ("a = 2", "=="),
            ("(a", "')'"),
            ("a b", "column 3"),
            ("a $ b", "'$'"),
            ("if a then b", "'else'"),
        ] {
            let e = parse(s).unwrap_err().to_string();
            assert!(e.contains(part), "{s}: {e}");
        }
    }
}
