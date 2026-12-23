//! Texte mit Platzhaltern, eine Auswahl aus ICU MessageFormat: `{name}`, `{n, number}`,
//! `{n, plural, =0 {none} one {# wolf} other {# wolves}}`, `{who, select, she {her} other {them}}`.
//! Geschweifte Klammern selbst schreibt man doppelt: `{{`.
use super::plural::{cardinal, number, ordinal, plain};
use anyhow::{Result, bail, ensure};

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Text(String),
    Arg(String),
    Number(String),
    /// Zahl oder Auswahl mit Fällen
    Choose {
        arg: String,
        kind: Kind,
        cases: Vec<(String, Vec<Part>)>,
    },
    /// `#`: die Zahl des Falls
    Count,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Plural,
    Ordinal,
    Select,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Text(String),
    Number(f64),
}
impl Arg {
    fn show(&self) -> String {
        match self {
            Self::Text(t) => t.clone(),
            Self::Number(n) => plain(*n),
        }
    }
}

pub fn parse(t: &str) -> Result<Vec<Part>> {
    let c: Vec<char> = t.chars().collect();
    let mut p = Parser { c: &c, at: 0 };
    let out = p.parts(0)?;
    ensure!(p.at == c.len(), "a '}}' too many");
    Ok(out)
}
struct Parser<'a> {
    c: &'a [char],
    at: usize,
}
impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.c.get(self.at).copied()
    }
    /// Bis zur schließenden Klammer. `deep`: in wie vielen Fällen, dort zählt `#`
    fn parts(&mut self, deep: u32) -> Result<Vec<Part>> {
        let (mut out, mut text) = (vec![], String::new());
        let flush = |text: &mut String, out: &mut Vec<Part>| {
            if !text.is_empty() {
                out.push(Part::Text(std::mem::take(text)));
            }
        };
        while let Some(c) = self.peek() {
            let double = self.c.get(self.at + 1) == Some(&c);
            match c {
                '{' if double => {
                    text.push('{');
                    self.at += 2;
                }
                '}' if double && deep == 0 => {
                    text.push('}');
                    self.at += 2;
                }
                '}' => break,
                '{' => {
                    flush(&mut text, &mut out);
                    self.at += 1;
                    out.push(self.placeholder(deep)?);
                }
                '#' if deep > 0 => {
                    flush(&mut text, &mut out);
                    self.at += 1;
                    out.push(Part::Count);
                }
                c => {
                    text.push(c);
                    self.at += 1;
                }
            }
        }
        flush(&mut text, &mut out);
        Ok(out)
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
        let w = self.c[from..self.at].iter().collect();
        self.space();
        w
    }
    fn expect(&mut self, c: char) -> Result<()> {
        ensure!(self.peek() == Some(c), "expected '{c}' at character {}", self.at + 1);
        self.at += 1;
        Ok(())
    }
    fn placeholder(&mut self, deep: u32) -> Result<Part> {
        let arg = self.word();
        ensure!(!arg.is_empty(), "a '{{' without a name after it at character {}, write '{{{{' for the sign", self.at);
        if self.peek() == Some('}') {
            self.at += 1;
            return Ok(Part::Arg(arg));
        }
        self.expect(',')?;
        let kind = match self.word().as_str() {
            "number" => {
                self.expect('}')?;
                return Ok(Part::Number(arg));
            }
            "plural" => Kind::Plural,
            "selectordinal" => Kind::Ordinal,
            "select" => Kind::Select,
            k => bail!("unknown kind '{k}' for {{{arg}}}. Available: number, plural, selectordinal, select"),
        };
        self.expect(',')?;
        let mut cases = vec![];
        loop {
            let name = self.word();
            if name.is_empty() {
                break;
            }
            self.expect('{')?;
            cases.push((name, self.parts(deep + 1)?));
            self.expect('}')?;
        }
        self.expect('}')?;
        ensure!(cases.iter().any(|c| c.0 == "other"), "{{{arg}, …}} needs the case 'other'");
        Ok(Part::Choose { arg, kind, cases })
    }
}

/// Einsetzen. Was fehlt, bleibt als `{name}` sichtbar
pub fn fill(parts: &[Part], lang: &str, args: &dyn Fn(&str) -> Option<Arg>) -> String {
    let mut out = String::new();
    put(parts, lang, args, None, &mut out);
    out
}
fn put(parts: &[Part], lang: &str, args: &dyn Fn(&str) -> Option<Arg>, count: Option<f64>, out: &mut String) {
    for p in parts {
        match p {
            Part::Text(t) => *out += t,
            Part::Arg(n) => *out += &args(n).map_or_else(|| format!("{{{n}}}"), |a| a.show()),
            Part::Number(n) => match args(n) {
                Some(Arg::Number(v)) => *out += &number(lang, v),
                a => *out += &a.map_or_else(|| format!("{{{n}}}"), |a| a.show()),
            },
            Part::Count => *out += &count.map_or("#".into(), |n| number(lang, n)),
            Part::Choose { arg, kind, cases } => {
                let v = args(arg);
                let n = match &v {
                    Some(Arg::Number(n)) => Some(*n),
                    Some(Arg::Text(t)) => t.parse().ok(),
                    None => None,
                };
                let exact = n.map(|n| format!("={}", plain(n)));
                let want = match (kind, n) {
                    (Kind::Plural, Some(n)) => cardinal(lang, n).to_string(),
                    (Kind::Ordinal, Some(n)) => ordinal(lang, n).to_string(),
                    _ => v.map_or_else(String::new, |v| v.show()),
                };
                let of = |k: &str| cases.iter().find(|c| c.0 == k);
                let hit = exact.and_then(|e| of(&e)).or_else(|| of(&want)).or_else(|| of("other"));
                if let Some((_, p)) = hit {
                    put(p, lang, args, n.or(count), out);
                }
            }
        }
    }
}
/// Namen aller Platzhalter
pub fn names(parts: &[Part]) -> Vec<String> {
    let mut out = vec![];
    for p in parts {
        match p {
            Part::Arg(n) | Part::Number(n) => out.push(n.clone()),
            Part::Choose { arg, cases, .. } => {
                out.push(arg.clone());
                cases.iter().for_each(|c| out.extend(names(&c.1)));
            }
            _ => {}
        }
    }
    out.sort();
    out.dedup();
    out
}
/// Fälle jeder Mehrzahl, um zu prüfen, ob eine Sprache alle hat
pub fn plurals(parts: &[Part]) -> Vec<Vec<String>> {
    let mut out = vec![];
    for p in parts {
        if let Part::Choose { kind, cases, .. } = p {
            if *kind == Kind::Plural {
                out.push(cases.iter().map(|c| c.0.clone()).collect());
            }
            cases.iter().for_each(|c| out.extend(plurals(&c.1)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(lang: &str, t: &str, n: f64) -> String {
        let args = |k: &str| match k {
            "n" => Some(Arg::Number(n)),
            "who" => Some(Arg::Text("she".into())),
            _ => None,
        };
        fill(&parse(t).unwrap(), lang, &args)
    }
    #[test]
    fn forms_follow_the_language() {
        let t = "{n, plural, =0 {no wolves} one {# wolf} other {# wolves}}";
        assert_eq!([0.0, 1.0, 12.0].map(|n| say("en", t, n)), ["no wolves", "1 wolf", "12 wolves"]);
        let t = "{n, plural, one {# волк} few {# волка} many {# волков} other {# волка}}";
        assert_eq!([1.0, 3.0, 12.0].map(|n| say("ru", t, n)), ["1 волк", "3 волка", "12 волков"]);
        assert_eq!(say("en", "{who, select, she {{n} of hers} other {theirs}}", 2.0), "2 of hers");
        assert_eq!(say("de", "{n, number} {{x}} {missing}", 12000.0), "12.000 {x} {missing}");
    }
    #[test]
    fn mistakes_are_named() {
        assert!(parse("{n, plural, one {a}}").unwrap_err().to_string().contains("other"));
        assert!(parse("{ }").unwrap_err().to_string().contains("without a name"));
        assert!(parse("{n, plurale, other {a}}").unwrap_err().to_string().contains("plurale"));
        assert_eq!(names(&parse("{a} {n, plural, other {{b}}}").unwrap()), ["a", "b", "n"]);
    }
}
