//! `skald example`: die großen Beispielspiele. Die Engine kennt keines davon, was es gibt, steht in `examples.toml`
//! neben ihr.
use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

const FILE: &str = "examples.toml";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    example: Vec<Example>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Example {
    name: String,
    about: String,
    /// Was es auf der Platte braucht
    size: String,
    /// Wie man es bekommt
    get: String,
}

/// `home`: Ordner der Engine
pub fn example(home: &Path) -> Result<String> {
    let f = home.join(FILE);
    let t = std::fs::read_to_string(&f).with_context(|| format!("{} is missing. Unpack Skald again.", f.display()))?;
    list(&t).with_context(|| f.display().to_string())
}
fn list(t: &str) -> Result<String> {
    let l: List = toml::from_str(t)?;
    let one = |e: &Example| {
        let get: String = e.get.trim().lines().map(|l| format!("    {l}\n")).collect();
        format!("{} ({})\n  {}\n{get}\n", e.name, e.size, e.about)
    };
    let all: String = l.example.iter().map(one).collect();
    Ok(format!(
        "Whole games made with Skald. You need none of them to make your own.\n\n{all}\
         Small games to start from:         skald new mygame\n\
         Every feature in a scene to read:  skald recipe\n"
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_list_can_be_read() {
        let t = super::example(&crate::boot::home().unwrap()).unwrap();
        assert!(t.contains("skald new mygame") && t.lines().count() > 8, "{t}");
        assert!(super::list("[[example]]\nname = \"a\"\nsice = 1").is_err());
    }
}
