use crate::tree;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::{fmt, fs::File, io::Read, path::Path};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Sum(String);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Sha256(String);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Commit(String);

impl Sum {
    pub fn of(content: &Sha256) -> Self {
        Self(format!("h1:{}", content.0))
    }
    pub fn of_files<'a>(files: impl IntoIterator<Item = (&'a str, &'a Sha256)>) -> Result<Self> {
        Ok(Self::of(&Sha256::of(lines(files)?.as_bytes())))
    }
    pub fn of_folder(dir: &Path) -> Result<Self> {
        let mut files = vec![];
        for path in tree::read(dir)?.files {
            let digest = Sha256::of_file(&dir.join(&path))?;
            files.push((path, digest));
        }
        Self::of_files(files.iter().map(|(path, digest)| (path.as_str(), digest)))
    }
    pub fn short(&self) -> &str {
        &self.0[3..11]
    }
}
impl Sha256 {
    pub fn of(bytes: &[u8]) -> Self {
        Self::told(&sha2::Sha256::digest(bytes))
    }
    pub fn of_file(path: &Path) -> Result<Self> {
        let cannot = || format!("{} cannot be read", path.display());
        let mut file = File::open(path).with_context(cannot)?;
        let mut hasher = sha2::Sha256::new();
        let mut part = vec![0; 1 << 16];
        loop {
            match file.read(&mut part).with_context(cannot)? {
                0 => return Ok(Self::told(&hasher.finalize())),
                n => hasher.update(&part[..n]),
            }
        }
    }
    fn told(digest: &[u8]) -> Self {
        Self(digest.iter().map(|b| format!("{b:02x}")).collect())
    }
}
fn lines<'a>(files: impl IntoIterator<Item = (&'a str, &'a Sha256)>) -> Result<String> {
    let mut files: Vec<_> = files.into_iter().filter(|f| !tree::left_out(f.0)).collect();
    files.sort();
    let mut text = String::new();
    for (i, (path, digest)) in files.iter().enumerate() {
        ensure!(!path.contains(['\n', '\r']), "{path:?} has a line break in its name, rename it");
        ensure!(i == 0 || files[i - 1].0 != *path, "'{path}' is there twice");
        text.push_str(&format!("{digest}  {path}\n"));
    }
    Ok(text)
}
impl TryFrom<String> for Sum {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        let good = text.strip_prefix("h1:").is_some_and(|t| is_hex(t, 64));
        if good {
            Ok(Self(text))
        } else {
            Err(format!("'{text}' is not a sum, it is h1: and 64 digits of 0-9 and a-f"))
        }
    }
}
impl TryFrom<String> for Sha256 {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        if is_hex(&text, 64) { Ok(Self(text)) } else { Err(format!("'{text}' is not 64 digits of 0-9 and a-f")) }
    }
}
impl TryFrom<String> for Commit {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        let good = is_hex(&text, 40) || is_hex(&text, 64);
        if good { Ok(Self(text)) } else { Err(format!("'{text}' is not a whole commit of Git, it has 40 digits")) }
    }
}
fn is_hex(text: &str, digits: usize) -> bool {
    text.len() == digits && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}
macro_rules! as_text {
    ($($kind:ident)*) => {$(
        impl From<$kind> for String {
            fn from(it: $kind) -> Self {
                it.0
            }
        }
        impl fmt::Display for $kind {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    )*};
}
as_text!(Sum Sha256 Commit);

#[cfg(test)]
mod tests;
