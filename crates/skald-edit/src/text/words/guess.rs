use super::Word;

#[derive(Clone, Debug, PartialEq)]
pub struct Pattern(Vec<String>);

const LEAST: usize = 2;

impl Pattern {
    pub fn of(code: &str, word: &Word) -> Option<Self> {
        let template = code.as_bytes().get(word.at.start) == Some(&b'`');
        let mut parts = match template {
            true => holes(&word.text, '{', |rest| rest.find('}').map(|n| n + 1)),
            false => holes(&word.text, '%', placeholder),
        };
        if word.joined[0] {
            parts.insert(0, String::new());
        }
        if word.joined[1] {
            parts.push(String::new());
        }
        let known: usize = parts.iter().map(|p| p.chars().filter(|c| c.is_alphanumeric()).count()).sum();
        (parts.len() > 1 && known >= LEAST).then_some(Self(parts))
    }
    pub fn fits(&self, name: &str) -> bool {
        let (first, last) = (&self.0[0], &self.0[self.0.len() - 1]);
        let Some(mut rest) = name.strip_prefix(first.as_str()) else { return false };
        for part in &self.0[1..self.0.len() - 1] {
            let Some(at) = rest.find(part.as_str()) else { return false };
            rest = &rest[at + part.len()..];
        }
        rest.ends_with(last.as_str())
    }
}
fn holes(text: &str, open: char, length: impl Fn(&str) -> Option<usize>) -> Vec<String> {
    let (mut parts, mut now, mut at) = (vec![], String::new(), 0);
    while let Some(c) = text[at..].chars().next() {
        match length(&text[at..]).filter(|_| c == open) {
            Some(n) => {
                parts.push(std::mem::take(&mut now));
                at += n;
            }
            None => {
                now.push(c);
                at += c.len_utf8();
            }
        }
    }
    parts.push(now);
    parts
}
fn placeholder(rest: &str) -> Option<usize> {
    let after = rest.strip_prefix('%')?;
    let n = after.find(|c: char| !c.is_ascii_digit() && !matches!(c, '-' | '.' | '+' | ' '))?;
    after[n..].starts_with(['d', 'i', 's', 'f', 'g', 'x', 'u', 'q', '*']).then_some(n + 2)
}

#[cfg(test)]
mod tests {
    use super::{super::words, *};
    fn fits(code: &str, name: &str) -> bool {
        let all = words("a.luau", code, name).unwrap();
        all.iter().filter_map(|w| Pattern::of(code, w)).any(|p| p.fits(name))
    }
    #[test]
    fn names_that_a_script_puts_together() {
        assert!(fits("e.model = \"rock_\" .. n", "rock_3"));
        assert!(fits("e.model = kind .. '_broken'", "vase_broken"));
        assert!(fits("e.model = `rock_{n}_wet`", "rock_12_wet"));
        assert!(fits("e.model = string.format(\"rock_%02d\", n)", "rock_07"));
        assert!(fits("e.model = 'a' .. 'rock' .. 'b'", "big_rocks"));
        assert!(!fits("e.model = \"rock_\" .. n", "tree_3"));
        assert!(!fits("e.model = \"rock_3\"", "rock_3"));
        assert!(!fits("print(\"100%\")", "100"));
        assert!(!fits("print(a .. \" \" .. b .. \"s\")", "rocks"));
    }
}
