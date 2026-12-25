//! Wege zu einem Wert: `light.power`, `path.2.0`, `set."inn/lamp".glow`.
use anyhow::{Result, ensure};

#[derive(Clone, Debug, PartialEq)]
pub struct Path(Vec<String>);

impl Path {
    pub fn parse(text: &str) -> Result<Self> {
        let (mut parts, mut part, mut quote, mut quoted) = (vec![], String::new(), None, false);
        for c in text.chars() {
            match (quote, c) {
                (None, '"' | '\'') => {
                    // Leerzeichen vor dem Anführungszeichen gehören nicht zum Namen
                    part.truncate(part.trim_end().len());
                    (quote, quoted) = (Some(c), true);
                }
                (Some(q), c) if q == c => quote = None,
                (None, '.') => {
                    ensure!(quoted || !part.trim().is_empty(), "'{text}' is not a key");
                    parts.push(if quoted { std::mem::take(&mut part) } else { part.trim().into() });
                    (part, quoted) = (String::new(), false);
                }
                (None, c) if quoted && c.is_whitespace() => {}
                (_, c) => part.push(c),
            }
        }
        ensure!(quote.is_none() && (quoted || !part.trim().is_empty()), "'{text}' is not a key");
        parts.push(if quoted { part } else { part.trim().into() });
        Ok(Self(parts))
    }
    pub fn below(front: &[&str], rest: &[String]) -> Self {
        Self(front.iter().map(|p| p.to_string()).chain(rest.iter().cloned()).collect())
    }
    pub fn first(&self) -> &str {
        &self.0[0]
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn parts(&self) -> &[String] {
        &self.0
    }
    /// Alles vor dem letzten Teil und der letzte
    pub fn split(&self) -> (&[String], &str) {
        let (last, rest) = self.0.split_last().unwrap();
        (rest, last)
    }
}

impl From<&[String]> for Path {
    fn from(parts: &[String]) -> Self {
        Self(parts.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quotes_hold_dots() {
        assert_eq!(Path::parse("set.\"a/b.c\".glow").unwrap().0, ["set", "a/b.c", "glow"]);
        assert_eq!(Path::parse(" a . b ").unwrap().0, ["a", "b"]);
        assert_eq!(Path::parse("a . \"b c\" ").unwrap().0, ["a", "b c"]);
        assert!(Path::parse("a..b").is_err() && Path::parse("").is_err() && Path::parse("\"a").is_err());
    }
}
