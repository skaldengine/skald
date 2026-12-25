use serde::{Deserialize, Serialize};
use std::fmt;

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
    pub fn short(&self) -> &str {
        &self.0[3..11]
    }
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
