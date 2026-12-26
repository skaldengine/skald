use super::{Element, Elements};
use std::fmt::{Display, Formatter, Result};

const LONGEST: usize = 100;

pub fn short(t: &str) -> String {
    let plain: String = t.chars().filter(|c| !('\u{e000}'..='\u{f8ff}').contains(c)).collect();
    let line = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(LONGEST) {
        Some((i, _)) => format!("{}…", &line[..i]),
        None => line,
    }
}
impl Display for Element {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{:1$}{2}", "", self.depth * 2, self.kind)?;
        if !self.name.is_empty() {
            write!(f, " {:?}", self.name)?;
        }
        if let Some(v) = &self.value {
            write!(f, " = {v:?}")?;
        }
        if let Some(l) = self.level.filter(|l| *l > 0) {
            write!(f, " level {l}")?;
        }
        let words = [
            (self.on == Some(true), " on"),
            (self.on == Some(false) && ["checkbox", "switch", "radio"].contains(&self.kind), " off"),
            (self.open == Some(true), " open"),
            (self.open == Some(false), " closed"),
            (!self.enabled, " disabled"),
            (!self.visible, " hidden"),
        ];
        words.iter().filter(|w| w.0).try_for_each(|w| f.write_str(w.1))?;
        if let Some(by) = &self.by {
            write!(f, " by {by}")?;
        }
        self.was.as_ref().map_or(Ok(()), |was| write!(f, " was {was:?}"))
    }
}
impl Display for Elements {
    fn fmt(&self, f: &mut Formatter) -> Result {
        self.0.iter().try_for_each(|e| writeln!(f, "{e}"))
    }
}

pub fn difference(old: &str, new: &str) -> Option<String> {
    let (a, b): (Vec<_>, Vec<_>) = (old.lines().collect(), new.lines().collect());
    if a == b {
        return None;
    }
    let (n, m) = (a.len(), b.len());
    let mut same = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            same[i][j] = if a[i] == b[j] { same[i + 1][j + 1] + 1 } else { same[i + 1][j].max(same[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, String::new());
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            (i, j) = (i + 1, j + 1);
        } else if j == m || i < n && same[i + 1][j] >= same[i][j + 1] {
            out += &format!("{:>4} - {}\n", i + 1, a[i]);
            i += 1;
        } else {
            out += &format!("{:>4} + {}\n", j + 1, b[j]);
            j += 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_difference_names_only_the_lines_that_changed() {
        assert_eq!(difference("a\nb\nc\n", "a\nb\nc\n"), None);
        let d = difference("a\nb\nc\n", "a\nx\nc\nd\n").unwrap();
        assert_eq!(d, "   2 - b\n   2 + x\n   4 + d\n");
    }
    #[test]
    fn names_are_one_short_line_without_symbols() {
        assert_eq!(short("\u{e12a}  Save\n all "), "Save all");
        assert_eq!(short(&"x".repeat(200)).chars().count(), LONGEST + 1);
    }
}
