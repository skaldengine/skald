use serde::{Deserialize, Serialize};
use std::{fmt, sync::Arc};

pub const DEPTH: usize = 64;

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Path(Arc<str>);

impl Path {
    pub fn new(text: &str) -> Result<Self, String> {
        if text.split('/').any(str::is_empty) {
            return Err(format!(
                "'{text}' is not a name. Write child or parent/child, with something on both sides of /"
            ));
        }
        if text.split('/').count() > DEPTH {
            return Err(format!("'{text}' lies deeper than {DEPTH} levels"));
        }
        Ok(Self(text.into()))
    }
    pub fn text(&self) -> &str {
        &self.0
    }
    pub fn name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or_default()
    }
    pub fn parent(&self) -> Option<Self> {
        self.0.rsplit_once('/').map(|(p, _)| Self(p.into()))
    }
    pub fn depth(&self) -> usize {
        self.0.split('/').count()
    }
    pub fn join(&self, below: &str) -> Result<Self, String> {
        Self::new(&format!("{self}/{below}"))
    }
    pub fn is_below(&self, other: &Self) -> bool {
        self.0.strip_prefix(other.text()).is_some_and(|rest| rest.starts_with('/'))
    }
    pub fn moved(&self, from: &Self, to: &Self) -> Option<Self> {
        if self == from {
            return Some(to.clone());
        }
        let rest = self.0.strip_prefix(from.text())?.strip_prefix('/')?;
        to.join(rest).ok()
    }
    pub fn ends_with(&self, word: &str) -> bool {
        self.0.strip_suffix(word).is_some_and(|front| front.is_empty() || front.ends_with('/'))
    }
    pub fn search(&self, word: &str) -> Vec<String> {
        if let Some(from_root) = word.strip_prefix('/') {
            return vec![from_root.into()];
        }
        let around = std::iter::successors(Some(self.clone()), Self::parent);
        around.map(|p| format!("{p}/{word}")).chain([word.into()]).collect()
    }
}
impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl TryFrom<String> for Path {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        Self::new(&text)
    }
}
impl From<Path> for String {
    fn from(path: Path) -> Self {
        path.text().into()
    }
}
