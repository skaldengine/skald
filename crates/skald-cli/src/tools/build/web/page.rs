use super::{Assets, Context, Path, PathBuf, Result, ensure};
use skald_core::{assets::GameInfo, files::within};

const PAGE: &str = include_str!("index.html");
const KINDS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

pub fn ending(p: &Path) -> String {
    p.extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase()
}
pub fn picture(a: &Assets) -> Result<Option<PathBuf>> {
    let own = &a.info.build.web.picture;
    if own.is_empty() {
        return Ok(KINDS.iter().map(|k| a.game.join(format!("cover.{k}"))).find(|p| p.is_file()));
    }
    let p = within(&a.game, own).context("[build.web] picture")?;
    ensure!(
        KINDS.contains(&&*ending(&p)),
        "[build.web] picture: '{own}' is no picture for a page, use one of these: {}",
        KINDS.join(", ")
    );
    ensure!(p.is_file(), "[build.web] picture: {} is missing", p.display());
    Ok(Some(p))
}
pub fn text(info: &GameInfo, player: &str, game: &str, picture: Option<&str>) -> Result<String> {
    let web = &info.build.web;
    ensure!(
        web.download.is_empty() || web.download.starts_with("https://"),
        "[build.web] download: '{}' has to begin with https://",
        web.download
    );
    let cover = picture.map_or(String::new(), |p| format!("background-image: url({p})"));
    let mut out = String::new();
    let mut rest = PAGE;
    while let Some((before, after)) = rest.split_once("{{") {
        let (key, next) = after.split_once("}}").context("the page has an open bracket")?;
        out += before;
        out += &match key {
            "title" => escaped(&info.title),
            "about" => escaped(&web.about),
            "download" => escaped(&web.download),
            "cover" => escaped(&cover),
            "player" => player.into(),
            "game" => game.into(),
            _ => anyhow::bail!("the page asks for '{key}'"),
        };
        rest = next;
    }
    Ok(out + rest)
}
pub fn escaped(t: &str) -> String {
    let one = |c: char| match c {
        '&' => "&amp;".into(),
        '<' => "&lt;".into(),
        '>' => "&gt;".into(),
        '"' => "&quot;".into(),
        '\'' => "&#39;".into(),
        c => c.to_string(),
    };
    t.chars().map(one).collect()
}
