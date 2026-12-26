use crate::{
    acts,
    commands::{COMMANDS, help},
};
use anyhow::{Result, bail, ensure};
use skald_packages::docs::Page;

macro_rules! pages { ($($n:literal),*) => { &[$(($n, include_str!(concat!("../../../../docs/en/", $n, ".md")))),*] } }
pub const DOCS: &[(&str, &str)] = pages!(
    "getting-started",
    "first-place",
    "first-3d-game",
    "first-character",
    "first-story-game",
    "first-online-game",
    "kinds-of-games",
    "building-blocks",
    "cookbook",
    "packages",
    "from-unity",
    "from-unreal",
    "from-godot",
    "agents",
    "editor",
    "seeing",
    "cli",
    "objects",
    "scene-format",
    "2d",
    "land",
    "lights",
    "picture",
    "transparency",
    "scripting",
    "debugging",
    "completion",
    "effects",
    "physics",
    "ai",
    "squads",
    "weapons",
    "abilities",
    "matches",
    "simulation",
    "factories",
    "sound",
    "making-sounds",
    "materials",
    "models",
    "first-shader",
    "shaders",
    "importing",
    "free-assets",
    "own-characters",
    "weather",
    "cars",
    "racing",
    "traffic",
    "planes",
    "traversal",
    "animation",
    "motion",
    "moves",
    "beasts",
    "riding",
    "bosses",
    "companions",
    "villages",
    "residents",
    "faces",
    "hair",
    "cutscenes",
    "settings",
    "dialogue",
    "quests",
    "texts",
    "ui",
    "first-screen",
    "screens",
    "saving",
    "networking",
    "worlds",
    "your-own-server",
    "testing",
    "playtest",
    "shipping",
    "browser",
    "performance",
    "upscaling",
    "calm",
    "graphics-cards",
    "demos",
    "architecture",
    "limitations",
    "changed-names"
);
const ALIAS: &[(&str, &str)] = &[
    ("particles", "effects"),
    ("inventory", "quests"),
    ("fx", "effects"),
    ("start", "getting-started"),
    ("first-game", "getting-started"),
    ("first-action-game", "first-3d-game"),
    ("first-2d-game", "2d"),
    ("first-multiplayer-game", "first-online-game"),
    ("kinds", "kinds-of-games"),
    ("blocks", "building-blocks"),
    ("parts", "building-blocks"),
    ("package", "packages"),
    ("assets", "free-assets"),
    ("polyhaven", "free-assets"),
    ("sounds", "making-sounds"),
    ("unity", "from-unity"),
    ("unreal", "from-unreal"),
    ("godot", "from-godot"),
    ("scripts", "scripting"),
    ("debug", "debugging"),
    ("debugger", "debugging"),
    ("breakpoint", "debugging"),
    ("vscode", "debugging"),
    ("autocomplete", "completion"),
    ("intellisense", "completion"),
    ("types", "completion"),
    ("formats", "scene-format"),
    ("graphics", "performance"),
    ("mcp", "agents"),
    ("packs", "shipping"),
    ("web", "browser"),
    ("doctor", "graphics-cards"),
    ("mocap", "motion"),
    ("help", "topics"),
    ("glass", "transparency"),
    ("veil", "transparency"),
    ("decals", "transparency"),
    ("import", "importing"),
    ("props", "models"),
    ("gltf", "importing"),
    ("blender", "importing"),
    ("mixamo", "own-characters"),
    ("vrm", "own-characters"),
    ("usd", "importing"),
    ("usdz", "importing"),
    ("rig", "own-characters"),
    ("mount", "riding"),
    ("horse", "riding"),
    ("fsr", "upscaling"),
    ("dlss", "upscaling"),
    ("xess", "upscaling"),
    ("flicker", "calm"),
    ("groom", "hair"),
    ("fur", "hair"),
    ("landscape", "land"),
    ("landscapes", "land"),
    ("terrain", "land"),
    ("biome", "land"),
    ("biomes", "land"),
    ("regions", "land"),
    ("splines", "land"),
];
fn topics(own: &[Page]) -> String {
    let list: String = DOCS
        .iter()
        .map(|(n, t)| format!("  {n:<17} {}\n", t.lines().next().unwrap_or("").trim_start_matches("# ")))
        .collect();
    let brought: String = own.iter().map(|p| format!("  {:<17} {}\n", p.address(), p.title())).collect();
    let brought = if own.is_empty() { brought } else { format!("Pages of this game and its packages:\n{brought}") };
    format!(
        "Topics for 'skald docs <topic>':\n{list}  {:<17} All live commands with their arguments\n{brought}\
         Any other word is searched for in all of them.\n",
        "commands"
    )
}
pub fn docs(topic: Option<&str>, own: &[Page]) -> Result<String> {
    let t = topic.unwrap_or("getting-started").trim().to_lowercase();
    let name = ALIAS.iter().find(|a| a.0 == t).map_or(t.as_str(), |a| a.1);
    if name == "topics" || name.is_empty() {
        return Ok(topics(own));
    }
    if name == "commands" {
        return Ok(format!(
            "# Commands for the running dev mode\n\n```\n{}```\n\n# Commands for objects, also without it\n\n```\n{}```\n",
            COMMANDS.iter().map(help).collect::<Vec<_>>().join("\n"),
            skald_edit::actions::ALL.iter().map(acts::help::action).collect::<Vec<_>>().join("\n")
        ));
    }
    if topic.is_some()
        && let Some(page) = brought(&t, own)?
    {
        let shadows = DOCS.iter().any(|d| d.0 == t);
        let more = format!("\nThis page comes from {}. The one of Skald: skald docs engine/{t}\n", of(page));
        return Ok(format!("{}\n{}", page.text.trim_end(), if shadows { more.as_str() } else { "" }));
    }
    let name = name.strip_prefix("engine/").unwrap_or(name);
    if let Some(d) = DOCS.iter().find(|d| d.0 == name) {
        let text: String =
            d.1.lines().filter(|l| !l.starts_with("<!--") && !l.starts_with("![")).flat_map(|l| [l, "\n"]).collect();
        return Ok(if topic.is_none() { format!("{text}\n{}", topics(own)) } else { text });
    }
    if let Some(now) = skald_packages::moved::page(name) {
        return Ok(now);
    }
    search(&t, own)
}
fn of(page: &Page) -> String {
    page.from.as_ref().map_or_else(|| "the game".into(), |p| format!("the package '{p}'"))
}
fn brought<'a>(t: &str, own: &'a [Page]) -> Result<Option<&'a Page>> {
    if let Some(page) = own.iter().find(|p| p.address().to_lowercase() == t) {
        return Ok(Some(page));
    }
    let same: Vec<&Page> = own.iter().filter(|p| p.name.to_lowercase() == t).collect();
    if let [a, b, ..] = same[..] {
        let (one, two) = (a.address(), b.address());
        bail!("{} and {} both have a page '{t}'. Read one of them: skald docs {one}, skald docs {two}", of(a), of(b));
    }
    Ok(same.first().copied())
}
fn search(t: &str, own: &[Page]) -> Result<String> {
    let words: Vec<&str> = t.split_whitespace().collect();
    let (mut out, mut n) = (String::new(), 0);
    let own: Vec<(String, &str)> = own.iter().map(|p| (p.address(), p.text.as_str())).collect();
    let own = own.iter().map(|(page, text)| (page.as_str(), *text));
    for (page, text) in own.chain(DOCS.iter().copied()) {
        let (mut section, mut shown) = ("", "");
        for l in text.lines() {
            if l.starts_with('#') {
                section = l.trim_start_matches(['#', ' ']);
            }
            let low = l.to_lowercase();
            if words.iter().all(|w| low.contains(w)) {
                n += 1;
                if n > 60 {
                    return Ok(out + "… more lines match. Add a word to narrow the search.\n");
                }
                if section != shown || shown.is_empty() {
                    out += &format!("\n{page}: {section}\n");
                    shown = section;
                }
                if !l.starts_with('#') {
                    out += &format!("  {}\n", l.trim());
                }
            }
        }
    }
    ensure!(n > 0, "'{t}' is neither a topic nor found in the documentation.\n{}", topics(&[]).trim_end());
    Ok(out.trim_start().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn docs_by_topic_and_word() {
        assert!(docs(None, &[]).unwrap().starts_with("# Getting started"));
        assert!(docs(Some("commands"), &[]).unwrap().contains("skald variants"));
        assert!(!docs(Some("editor"), &[]).unwrap().contains("../media/"), "a terminal shows no pictures");
        assert!(docs(Some("sun_angle"), &[]).unwrap().contains("scene-format: "));
        assert!(docs(Some("nosuchword"), &[]).is_err());
    }
    #[test]
    fn a_package_brings_pages() {
        let page = |from: Option<&str>, name: &str, text: &str| Page {
            from: from.map(String::from),
            name: name.into(),
            text: text.into(),
        };
        let own = [
            page(Some("lamps"), "lamps", "# Lamps\n\nA lamp glimmers."),
            page(Some("lamps"), "racing", "# Racing with lamps"),
            page(Some("lamps"), "care", "# Care of lamps"),
            page(Some("lights"), "care", "# Care of lights"),
            page(None, "story", "# The story"),
        ];
        let read = |t: &str| docs(Some(t), &own).unwrap();
        assert!(read("lamps").starts_with("# Lamps") && read("lamps/lamps").starts_with("# Lamps"));
        assert!(read("story").starts_with("# The story"));
        assert!(read("racing").contains("skald docs engine/racing") && read("racing").contains("the package 'lamps'"));
        assert_eq!(read("engine/racing"), docs(Some("racing"), &[]).unwrap());
        assert!(read("glimmers").starts_with("lamps/lamps: Lamps"));
        assert!(read("topics").contains("lamps/care") && !docs(Some("topics"), &[]).unwrap().contains("packages:"));
        let e = docs(Some("care"), &own).unwrap_err().to_string();
        assert!(e.contains("'lamps'") && e.contains("'lights'") && e.contains("skald docs lights/care"), "{e}");
        assert!(read("lights/care").starts_with("# Care of lights"));
    }
}
