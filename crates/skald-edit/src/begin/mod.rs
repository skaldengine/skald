mod bus;
mod player;
pub mod shader;
mod texts;

pub use bus::{BUSES, find as find_sound, set as set_sound};
pub use player::{action, label, option};

use crate::{Named, Project};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use skald_core::scene::flat2d::ENDINGS;

pub const KINDS: &[&str] = &[
    "script", "part", "bot", "talk", "quest", "fact", "moves", "anims", "sprite", "tiles", "shader", "action",
    "option", "bus", "file",
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Wish<'a> {
    pub like: Option<&'a str>,
    pub scene: Option<&'a str>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub file: String,
    pub name: String,
}

pub fn begin(p: &mut Project, kind: &str, name: &str, wish: &Wish) -> Result<Made> {
    ensure!(wish.like.is_none() || kind == "shader", "--like belongs to a shader. Copy a file with: skald file copy");
    let name = name.trim();
    match kind {
        "script" | "part" => script(p, kind == "part", name),
        "bot" => {
            let name = file_name(name)?;
            text(p, "test", format!("bots/{name}.luau"), &name, &texts::bot(wish.scene.unwrap_or("start")))
        }
        "talk" => {
            let name = file_name(name)?;
            text(p, "conversation", format!("dialogue/{name}.talk"), &name, texts::TALK)
        }
        "sprite" => {
            let name = of_picture(p, "sprites", name)?;
            let begin = texts::SPRITE.replace("{name}", &name);
            text(p, "sprite", format!("sprites/{name}.toml"), &name, &begin)
        }
        "file" => file(p, name),
        "quest" => quest(p, name),
        "fact" => fact(p, name),
        "moves" => moves(p, &file_name(name)?),
        "anims" => anims(p, &file_name(name)?),
        "tiles" => {
            let name = of_picture(p, "tiles", name)?;
            tiles(p, &name)
        }
        "shader" => {
            let (name, like) = (shader::name(name)?, shader::text(wish.like.unwrap_or("surface"))?);
            text(p, "shader", format!("shaders/{name}.slang"), &name, &shader::named(like, "", &name))
        }
        "action" => action(p, name),
        "option" => option(p, name),
        "bus" => bus::begin(p, &file_name(name)?),
        _ => anyhow::bail!("'{kind}' cannot be begun. Here are: {}", KINDS.join(", ")),
    }
}
pub fn file_name(name: &str) -> Result<String> {
    let n = name.trim().to_lowercase().replace([' ', '/', '\\', '.'], "_");
    ensure!(!n.is_empty(), "it needs a name");
    Ok(n)
}
fn of_picture(p: &Project, folder: &str, name: &str) -> Result<String> {
    let has = |end: &&str| p.game().join(format!("{folder}/{name}.{end}")).is_file();
    if ENDINGS.iter().any(|end| has(end)) { Ok(name.into()) } else { file_name(name) }
}
fn text(p: &mut Project, what: &str, file: String, name: &str, text: &str) -> Result<Made> {
    p.transact(&format!("New {what} {name}"), |p| {
        p.create(&file)?;
        p.set_text(&file, text)
    })?;
    Ok(Made { file, name: name.into() })
}
fn script(p: &mut Project, is_part: bool, name: &str) -> Result<Made> {
    let name = name.strip_prefix("scripts/").unwrap_or(name);
    let name = name.strip_suffix(".luau").unwrap_or(name);
    let name = if is_part { format!("parts/{}", name.trim_start_matches("parts/")) } else { name.to_string() };
    Named::Script.check(&name)?;
    let (begin, short) = match name.strip_prefix("parts/") {
        Some(short) => (texts::PART, short),
        None => (texts::MODULE, &name[..]),
    };
    text(p, "script", format!("scripts/{name}.luau"), &name, &begin.replace("{name}", short))
}
fn file(p: &mut Project, name: &str) -> Result<Made> {
    let name = name.trim_end_matches(".toml").replace('\\', "/").replace(' ', "_");
    let good = |c: char| c.is_alphanumeric() || "_-/".contains(c);
    let fine = !name.is_empty() && name.chars().all(good) && !name.split('/').any(str::is_empty);
    ensure!(fine, "A file is called like characters/wolf, with letters, digits, _ and -");
    text(p, "file", format!("{name}.toml"), &name, &format!("# {name}\n"))
}
fn quest(p: &mut Project, title: &str) -> Result<Made> {
    let name = file_name(title)?;
    let file = format!("quests/{name}.toml");
    p.transact(&format!("New quest {name}"), |p| {
        p.create(&file)?;
        p.set(p.root(&file).context("the file is gone")?, "title", json!(title))?;
        p.add_table(&file, "step", true, json!({ "id": "first", "text": "What the player has to do" }))
    })?;
    Ok(Made { file, name })
}
fn fact(p: &mut Project, name: &str) -> Result<Made> {
    const FILE: &str = "facts.toml";
    let name = name.replace([' ', '-'], "_");
    let ok = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
    let fine = !name.is_empty() && name.chars().all(ok) && !name.split('.').any(str::is_empty);
    ensure!(fine, "A fact is called like gate_open or mara.met, with letters, digits and _");
    p.transact(&format!("New fact {name}"), |p| {
        p.open_or_create(FILE)?;
        let (table, own) = match name.split_once('.') {
            None => (p.root(FILE).context("the file is gone")?, &name[..]),
            Some((group, own)) => match p.table(FILE, group) {
                Some(table) => (table, own),
                None => (p.add_table(FILE, group, false, json!({}))?, own),
            },
        };
        ensure!(p.get(table, own).is_none(), "There already is a fact {name}");
        p.set(table, own, json!(false))
    })?;
    Ok(Made { file: FILE.into(), name })
}
fn moves(p: &mut Project, name: &str) -> Result<Made> {
    let file = format!("moves/{name}.toml");
    p.transact(&format!("New movement graph {name}"), |p| {
        p.create(&file)?;
        p.set(p.root(&file).context("the file is gone")?, "start", json!("free"))?;
        p.insert(&file, None, "[state.free]\nrest = true\n")
    })?;
    Ok(Made { file, name: name.into() })
}
fn anims(p: &mut Project, name: &str) -> Result<Made> {
    let file = format!("anims/{name}.toml");
    p.transact(&format!("New animation file {name}"), |p| {
        p.create(&file)?;
        p.add_table(&file, "stand", false, json!({ "key": [{ "t": 0 }] }))
    })?;
    Ok(Made { file, name: name.into() })
}
fn tiles(p: &mut Project, name: &str) -> Result<Made> {
    let file = format!("tiles/{name}.toml");
    p.transact(&format!("New tile set {name}"), |p| {
        p.create(&file)?;
        p.set(p.root(&file).context("the file is gone")?, "size", json!(16))
    })?;
    Ok(Made { file, name: name.into() })
}
