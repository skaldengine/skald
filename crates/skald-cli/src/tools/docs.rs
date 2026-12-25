//! Die eingebaute Anleitung: Themen ausgeben und durchsuchen. Neue Seiten kommen in `DOCS`.
use crate::{
    acts,
    commands::{COMMANDS, help},
};
use anyhow::Result;

macro_rules! pages { ($($n:literal),*) => { &[$(($n, include_str!(concat!("../../../../docs/en/", $n, ".md")))),*] } }
/// Die englische Anleitung aus `docs/en`, fest eingebaut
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
    "scene-format",
    "2d",
    "land",
    "lights",
    "picture",
    "transparency",
    "scripting",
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
    "own-characters",
    "weather",
    "cars",
    "racing",
    "racing-game",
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
    "screens",
    "saving",
    "networking",
    "worlds",
    "your-own-server",
    "testing",
    "playtest",
    "shipping",
    "performance",
    "upscaling",
    "calm",
    "graphics-cards",
    "demos",
    "architecture",
    "limitations"
);
/// Kurze und frühere Namen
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
    ("sounds", "making-sounds"),
    ("unity", "from-unity"),
    ("unreal", "from-unreal"),
    ("godot", "from-godot"),
    ("scripts", "scripting"),
    ("formats", "scene-format"),
    ("graphics", "performance"),
    ("mcp", "agents"),
    ("skripte", "scripting"),
    ("formate", "scene-format"),
    ("grafik", "performance"),
    ("befehle", "commands"),
    ("packs", "shipping"),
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
    ("hochrechnen", "upscaling"),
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
fn topics() -> String {
    let list: String = DOCS
        .iter()
        .map(|(n, t)| format!("  {n:<17} {}\n", t.lines().next().unwrap_or("").trim_start_matches("# ")))
        .collect();
    format!(
        "Topics for 'skald docs <topic>':\n{list}  {:<17} All live commands with their arguments\n\
         Any other word is searched for in all of them.\n",
        "commands"
    )
}
/// Ein Thema ausgeben oder, wenn es keins ist, alle Zeilen mit diesen Wörtern
pub fn docs(topic: Option<&str>) -> Result<String> {
    let t = topic.unwrap_or("getting-started").trim().to_lowercase();
    let name = ALIAS.iter().find(|a| a.0 == t).map_or(t.as_str(), |a| a.1);
    if name == "topics" || name.is_empty() {
        return Ok(topics());
    }
    if name == "commands" {
        return Ok(format!(
            "# Commands for the running dev mode\n\n```\n{}```\n\n# Commands for objects, also without it\n\n```\n{}```\n",
            COMMANDS.iter().map(help).collect::<Vec<_>>().join("\n"),
            skald_edit::actions::ALL.iter().map(acts::help::action).collect::<Vec<_>>().join("\n")
        ));
    }
    if let Some(d) = DOCS.iter().find(|d| d.0 == name) {
        let text: String = d.1.lines().filter(|l| !l.starts_with("<!--")).flat_map(|l| [l, "\n"]).collect();
        return Ok(if topic.is_none() { format!("{text}\n{}", topics()) } else { text });
    }
    search(&t)
}
/// Alle Zeilen, in denen jedes der Wörter vorkommt, nach Seite und Abschnitt
fn search(t: &str) -> Result<String> {
    let words: Vec<&str> = t.split_whitespace().collect();
    let (mut out, mut n) = (String::new(), 0);
    for (page, text) in DOCS {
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
    anyhow::ensure!(n > 0, "'{t}' is neither a topic nor found in the documentation.\n{}", topics().trim_end());
    Ok(out.trim_start().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn docs_by_topic_and_word() {
        assert!(docs(None).unwrap().starts_with("# Getting started"));
        assert_eq!(docs(Some("skripte")).unwrap(), docs(Some("scripting")).unwrap());
        assert!(docs(Some("commands")).unwrap().contains("skald variants"));
        assert!(docs(Some("sun_angle")).unwrap().contains("scene-format: "));
        assert!(docs(Some("nosuchword")).is_err());
    }
}
