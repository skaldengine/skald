use super::work::Hit;

pub const KINDS: [(&str, &str); 4] =
    [("", "Everything"), ("model", "Models"), ("surface", "Surfaces"), ("sky", "Skies")];
pub const SIZES: [&str; 3] = ["1k", "2k", "4k"];
pub const PAGE: usize = 48;
pub const MOST: usize = 192;

#[derive(Clone, PartialEq, Debug)]
pub enum Order {
    Search { words: String, kind: &'static str, shown: usize, pictures: bool },
    Add { hit: Hit, size: &'static str, name: Option<String> },
}
impl Order {
    pub fn args(&self) -> Vec<String> {
        let mut out = vec!["assets".to_string()];
        let mut put = |words: &[&str]| out.extend(words.iter().map(|w| w.to_string()));
        match self {
            Self::Search { words, kind, shown, pictures } => {
                put(&["search", "--limit", &shown.to_string()]);
                if !kind.is_empty() {
                    put(&["--kind", kind]);
                }
                if *pictures {
                    put(&["--small"]);
                }
                let words: Vec<&str> = words.split_whitespace().collect();
                if !words.is_empty() {
                    put(&["--"]);
                    put(&words);
                }
            }
            Self::Add { hit, size, name } => {
                put(&["add", "--size", size]);
                if let Some(name) = name {
                    put(&["--name", name]);
                }
                put(&["--", &hit.name]);
            }
        }
        out
    }
    pub fn title(&self) -> &str {
        match self {
            Self::Search { .. } => "",
            Self::Add { hit, .. } => &hit.title,
        }
    }
}
