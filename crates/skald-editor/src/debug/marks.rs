use serde::{Deserialize, Serialize};
use skald_core::script::debug::Break;
use std::collections::BTreeMap;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Marks {
    pub errors: bool,
    files: BTreeMap<String, Vec<Break>>,
    #[serde(skip)]
    texts: BTreeMap<String, String>,
}
impl Marks {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
    pub fn files(&self) -> Vec<String> {
        self.files.keys().cloned().collect()
    }
    pub fn of(&self, file: &str) -> &[Break] {
        self.files.get(file).map(|b| b.as_slice()).unwrap_or_default()
    }
    pub fn at(&self, file: &str, line: u32) -> Option<&Break> {
        self.of(file).iter().find(|b| b.line == line)
    }
    pub fn set(&mut self, file: &str, line: u32, f: impl FnOnce(&mut Break)) {
        let all = self.files.entry(file.into()).or_default();
        let k = all.iter().position(|b| b.line == line).unwrap_or_else(|| {
            all.push(Break { line, ..Default::default() });
            all.len() - 1
        });
        f(&mut all[k]);
        all.sort_by_key(|b| b.line);
    }
    pub fn remove(&mut self, file: &str, line: u32) {
        self.keep(file, |b| (b.line != line).then_some(b));
    }
    pub fn clear(&mut self) -> Vec<String> {
        std::mem::take(&mut self.files).into_keys().collect()
    }
    pub fn follow(&mut self, file: &str, text: &str) -> bool {
        let before = match self.texts.get(file) {
            Some(t) if t == text => return false,
            _ => self.texts.insert(file.into(), text.into()),
        };
        let (Some(before), old) = (before, self.of(file).to_vec()) else { return false };
        self.keep(file, |b| Some(Break { line: moved(&before, text, b.line)?, ..b }));
        self.of(file) != old
    }
    pub fn renamed(&mut self, from: &str, to: &str) {
        if let Some(all) = self.files.remove(from) {
            self.files.insert(to.into(), all);
        }
        if let Some(text) = self.texts.remove(from) {
            self.texts.insert(to.into(), text);
        }
    }
    fn keep(&mut self, file: &str, f: impl FnMut(Break) -> Option<Break>) {
        let Some(all) = self.files.remove(file) else { return };
        let mut all: Vec<Break> = all.into_iter().filter_map(f).collect();
        all.dedup_by_key(|b| b.line);
        if !all.is_empty() {
            self.files.insert(file.into(), all);
        }
    }
}

pub fn moved(before: &str, after: &str, line: u32) -> Option<u32> {
    if before == after {
        return Some(line);
    }
    let [a, b]: [Vec<&str>; 2] = [before, after].map(|t| t.split('\n').collect());
    let head = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let rest = a.len().min(b.len()) - head;
    let tail = a.iter().rev().zip(b.iter().rev()).take(rest).take_while(|(x, y)| x == y).count();
    let at = (line as usize).saturating_sub(1);
    let to = if at < head {
        at
    } else if at + tail >= a.len() {
        at + b.len() - a.len()
    } else if head + tail < b.len() {
        at.min(b.len() - tail - 1)
    } else {
        return None;
    };
    Some(to as u32 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "one\ntwo\nthree\nfour";

    #[test]
    fn a_line_moves_with_what_is_written_above_it() {
        let to = |after: &str, line| moved(TEXT, after, line);
        assert_eq!(to("one\nnew\ntwo\nthree\nfour", 2), Some(3));
        assert_eq!(to("one\nnew\ntwo\nthree\nfour", 1), Some(1));
        assert_eq!(to("one\ntwo\n\nthree\nfour", 2), Some(2));
        assert_eq!(to("one\nthree\nfour", 4), Some(3));
        assert_eq!(to("one\ntwo and a half\nthree\nfour", 2), Some(2));
        assert_eq!(to("one\ntw\no\nthree\nfour", 2), Some(2));
    }
    #[test]
    fn a_deleted_line_takes_its_breakpoint_along() {
        assert_eq!(moved(TEXT, "one\nthree\nfour", 2), None);
        assert_eq!(moved(TEXT, "one\nfour", 3), None);
        assert_eq!(moved(TEXT, "one\nnew\nfour", 3), Some(2));
        assert_eq!(moved(TEXT, "", 4), Some(1));
        assert_eq!(moved("a", "a\nb", 9), Some(10));
    }
    #[test]
    fn breakpoints_follow_the_text_and_the_name_of_their_file() {
        let mut m = Marks::default();
        let f = "scripts/a.luau";
        assert!(!m.follow(f, TEXT) && m.is_empty());
        m.set(f, 3, |_| {});
        m.set(f, 2, |b| b.condition = Some("hp < 3".into()));
        assert_eq!(m.of(f).iter().map(|b| b.line).collect::<Vec<_>>(), [2, 3]);
        assert!(m.follow(f, "zero\none\ntwo\nthree\nfour"));
        assert!(m.at(f, 3).is_some_and(|b| b.condition.as_deref() == Some("hp < 3")) && m.at(f, 2).is_none());
        assert!(m.follow(f, "zero\none\nthree\nfour") && m.of(f).len() == 1);
        m.renamed(f, "scripts/b.luau");
        assert_eq!((m.of(f).len(), m.files()), (0, vec!["scripts/b.luau".to_string()]));
        m.remove("scripts/b.luau", 3);
        assert!(m.is_empty());
    }
    #[test]
    fn what_is_written_down_comes_back() {
        let mut m = Marks { errors: true, ..Default::default() };
        m.set("scripts/a.luau", 7, |b| b.log = Some("hp is {hp}".into()));
        let text = serde_json::to_string(&m).unwrap();
        let back: Marks = serde_json::from_str(&text).unwrap();
        assert!(back.errors);
        assert_eq!(back.of("scripts/a.luau"), m.of("scripts/a.luau"));
    }
}
