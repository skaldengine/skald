use crate::text::{Edits, Page, quote, scan};
use anyhow::{Context, Result, bail};
use skald_packages::Version;

pub const FORMAT: i64 = 2;
pub(crate) const ENGLISH: &str = "0.3.0";

pub struct Head {
    pub format: i64,
    pub newer: Option<String>,
    pub old_words: bool,
}
impl Head {
    pub fn read(text: &str, engine: &str) -> Result<Self> {
        let table: toml::Table = text.parse().context("error in game.toml")?;
        let format = match table.get("format") {
            None => 1,
            Some(f) => f.as_integer().context("game.toml: format has to be a number: format = 2")?,
        };
        if format > FORMAT {
            bail!("game.toml: format = {format} was written by a newer Skald, get the newest one to open this game");
        }
        let used = table.get("engine").and_then(|e| e.as_str());
        let own = Version::of(engine);
        let newer = used.filter(|e| own.is_some() && Version::of(e) > own).map(String::from);
        let before = |e: &str| Version::of(e).is_some_and(|v| Some(v) < Version::of(ENGLISH));
        Ok(Self { format, newer, old_words: used.is_none_or(before) })
    }
}

pub fn stamp(page: &mut Page, engine: &str, format: bool) -> Result<()> {
    let (tables, mut edits) = (scan(&page.text), Edits::default());
    let root = &tables[0].entries;
    let mut lines = String::new();
    match root.iter().find(|e| e.names().eq(["engine"])) {
        Some(e) if page.text[e.value.clone()] != quote(engine) => edits.put(e.value.clone(), quote(engine)),
        Some(_) => {}
        None => lines += &format!("engine = {}\n", quote(engine)),
    }
    if format {
        lines += &format!("format = {FORMAT}\n");
    }
    let at = root.first().map_or(0, |e| e.lines.start);
    if !lines.is_empty() {
        edits.add_lines(&page.text, at, &lines);
    }
    page.apply(edits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_goes_to_the_top_and_comments_stay() {
        let mut page = Page::new("# Mine\n\n# The name\ntitle = \"A\" # short\n[save]\nslots = 3\n");
        stamp(&mut page, "0.3.0", true).unwrap();
        let once = "# Mine\n\n# The name\nengine = \"0.3.0\"\nformat = 2\ntitle = \"A\" # short\n[save]\nslots = 3\n";
        assert_eq!(page.text, once);
        stamp(&mut page, "0.3.0", false).unwrap();
        assert_eq!(page.text, once);
        stamp(&mut page, "0.4.0", false).unwrap();
        assert_eq!(page.text, once.replace("0.3.0", "0.4.0"));
        let mut bare = Page::new("");
        stamp(&mut bare, "0.3.0", false).unwrap();
        assert_eq!(bare.text, "engine = \"0.3.0\"\n");
    }
    #[test]
    fn only_a_game_from_before_the_english_names_has_old_words() {
        let old = |text: &str| Head::read(text, "0.9.0").unwrap().old_words;
        assert!(old("") && old("engine = \"0.2.1\"") && old("format = 2"));
        assert!(!old("engine = \"0.3.0\"") && !old("engine = \"nightly\""));
    }
    #[test]
    fn a_newer_game_is_noticed() {
        assert!(Head::read("engine = \"0.10.0\"", "0.9.0").unwrap().newer.is_some());
        assert!(Head::read("engine = \"nightly\"", "0.9.0").unwrap().newer.is_none());
        assert!(Head::read("engine = \"0.9.0\"", "0.9.0").unwrap().newer.is_none());
        assert!(Head::read("engine = \"0.3.0\"", "nightly").unwrap().newer.is_none());
        assert!(Head::read("format = 3", "0.9.0").is_err());
    }
}
