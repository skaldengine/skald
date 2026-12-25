use std::{fmt, io, path::Path};

pub type Result<T> = std::result::Result<T, Fail>;

const LONGEST: usize = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    Address,
    Answer,
    Archive,
    Content,
    File,
    Full,
    Git,
    Gone,
    Login,
    Missing,
    NoGit,
    Offline,
    Server,
    Spoiled,
    Stopped,
    Trust,
    Unsafe,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fail {
    pub code: Code,
    pub text: String,
}

impl Fail {
    pub(crate) fn new(code: Code, text: impl Into<String>) -> Self {
        Self { code, text: text.into() }
    }
    pub(crate) fn file(e: &io::Error, path: &Path) -> Self {
        let path = path.display();
        match e.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => {
                Self::new(Code::Full, format!("the disk is full, {path} cannot be written. Make room and try again"))
            }
            _ => Self::new(Code::File, format!("{path} cannot be read or written: {e}")),
        }
    }
    pub(crate) fn passes(&self) -> bool {
        matches!(self.code, Code::Offline | Code::Server)
    }
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Fail {}

pub(crate) trait At<T> {
    fn at(self, path: &Path) -> Result<T>;
}

impl<T> At<T> for io::Result<T> {
    fn at(self, path: &Path) -> Result<T> {
        self.map_err(|e| Fail::file(&e, path))
    }
}

pub(crate) fn clean(text: impl fmt::Display) -> String {
    let words: Vec<String> = text.to_string().split_whitespace().map(bare).collect();
    let text = words.join(" ");
    let mut short: String = text.chars().take(LONGEST).map(|c| if hidden(c) { '?' } else { c }).collect();
    if text.chars().nth(LONGEST).is_some() {
        short.push('…');
    }
    short
}

fn hidden(c: char) -> bool {
    let unseen = matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    unseen || c.is_control()
}

fn bare(word: &str) -> String {
    let Some((scheme, rest)) = word.split_once("://") else { return word.into() };
    let (host, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let host = host.rsplit('@').next().unwrap_or_default();
    let path = path.split(['?', '#']).next().unwrap_or_default();
    format!("{scheme}://{host}{path}")
}
