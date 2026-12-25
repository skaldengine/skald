use std::{fmt, sync::Arc};

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct At {
    pub file: Arc<str>,
    pub line: u32,
}
impl At {
    pub fn new(file: &str, line: u32) -> Self {
        Self { file: file.into(), line }
    }
    pub fn fault(&self, text: impl Into<String>) -> Fault {
        Fault { at: self.clone(), text: text.into() }
    }
    pub fn fail<T>(&self, text: impl Into<String>) -> Result<T, Fault> {
        Err(self.fault(text))
    }
}
impl fmt::Display for At {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Fault {
    pub at: At,
    pub text: String,
}
impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.at, self.text)
    }
}
impl std::error::Error for Fault {}

pub fn closest<'a>(word: &str, among: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let most = 1 + word.chars().count() / 4;
    let near = among.into_iter().map(|w| (changes(word, w), w)).filter(|(n, _)| *n <= most);
    near.min_by_key(|(n, _)| *n).map(|(_, w)| w)
}
fn changes(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = std::mem::replace(&mut row[0], i + 1);
        for (k, y) in b.iter().enumerate() {
            let swap = corner + usize::from(x != *y);
            corner = row[k + 1];
            row[k + 1] = swap.min(corner + 1).min(row[k] + 1);
        }
    }
    row[b.len()]
}
