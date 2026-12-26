use super::docs::DOCS;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_core::{
    assets::Folder,
    files::Workspace,
    script::{aliases, modules, plugin, types},
};
use std::{fs, path::Path};

const FILE: &str = "types/skald.d.luau";
const PLACE: &str = "cache/types";
const PLUGIN: &str = "cache/types/plugin.luau";
const STAMP: &str = "cache/types/version.txt";
const ALIASES: &str = ".luaurc";

pub fn run(root: &Workspace, game: &str) -> Result<Value> {
    let a = Folder::open(root, game)?;
    let changed = library(&a)? | write(&a)?;
    Ok(json!({
        "file": a.game.join(FILE),
        "changed": changed,
        "next": "VS Code: run 'skald vscode' once, open the folder of the game and say yes when it asks about completion. \
                 Another editor: give its language server luau-lsp these settings. 'skald dev' keeps the files up to \
                 date from now on",
        "settings": {
            "luau-lsp.platform.type": "standard",
            "luau-lsp.sourcemap.enabled": false,
            "luau-lsp.types.definitionFiles": { "@skald": FILE },
            "luau-lsp.plugins.enabled": true,
            "luau-lsp.plugins.paths": [PLUGIN],
            "luau-lsp.ignoreGlobs": ["cache/**"],
        },
    }))
}
pub fn renew(a: &Folder) -> Result<bool> {
    if !a.game.join(FILE).is_file() {
        return Ok(false);
    }
    let old = fs::read_to_string(a.game.join(STAMP)).is_ok_and(|v| v == env!("CARGO_PKG_VERSION"));
    let new = !old && library(a)?;
    Ok(write(a)? | new)
}
fn library(a: &Folder) -> Result<bool> {
    let pages: Vec<&str> = DOCS.iter().map(|d| d.1).collect();
    let mut new = false;
    for (file, text) in modules(&pages) {
        new |= put(&a.game.join(PLACE).join(file), &text)?;
    }
    Ok(new | put(&a.game.join(STAMP), env!("CARGO_PKG_VERSION"))?)
}
fn write(a: &Folder) -> Result<bool> {
    let new = put(&a.game.join(FILE), &types(&a.packs)?)? | put(&a.game.join(PLUGIN), &plugin(&a.packs))?;
    let at = a.game.join(ALIASES);
    let all = aliases(&a.packs);
    let own = fs::read_to_string(&at).map_or(true, |known| is_ours(&known, &all));
    Ok(new | (own && put(&at, &all)?))
}
fn is_ours(known: &str, new: &str) -> bool {
    let read = |text: &str| serde_json::from_str::<serde_json::Map<String, Value>>(text).ok();
    let (Some(known), Some(new)) = (read(known), read(new)) else { return false };
    known.iter().all(|(key, value)| key == "aliases" || new.get(key) == Some(value))
}
fn put(at: &Path, text: &str) -> Result<bool> {
    let text = text.replace("\r\n", "\n");
    if fs::read_to_string(at).is_ok_and(|old| old.replace("\r\n", "\n") == text) {
        return Ok(false);
    }
    let told = || format!("{} cannot be written", at.display());
    if let Some(dir) = at.parent() {
        fs::create_dir_all(dir).with_context(told)?;
    }
    fs::write(at, text).with_context(told)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_types_are_written_once_and_kept_up_to_date() {
        let dir = std::env::temp_dir().join(format!("skald-cli-types-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(dir.join("scripts/components")).unwrap();
        fs::write(dir.join("game.toml"), "title = \"T\"\nstart = \"start\"\n").unwrap();
        fs::write(dir.join("materials.toml"), "").unwrap();
        let (root, game) = Workspace::of(&dir, &dir);
        let a = Folder::open(&root, &game).unwrap();
        assert!(!renew(&a).unwrap() && !dir.join("types").exists());
        assert_eq!(run(&root, &game).unwrap()["changed"], true);
        assert_eq!(run(&root, &game).unwrap()["changed"], false);
        let own = "local Lamp = component({ power = 3 })\nreturn Lamp\n";
        fs::write(dir.join("scripts/components/lamp.luau"), own).unwrap();
        assert!(renew(&a).unwrap());
        let text = fs::read_to_string(dir.join(FILE)).unwrap();
        assert!(text.contains("export type Lamp = {") && text.contains("    power: number,"));
        let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();
        assert!(read(PLUGIN).contains("[\"scripts/components/lamp.luau\"] = \"Lamp\""));
        let menu = read("cache/types/skald/menu/init.luau");
        assert!(menu.contains(" --- ") && menu.lines().count() > 20);
        assert!(!Workspace::is_source(&dir, &dir.join(PLUGIN)));
        fs::remove_file(dir.join(STAMP)).unwrap();
        fs::remove_file(dir.join("cache/types/skald/menu/init.luau")).unwrap();
        assert!(renew(&a).unwrap() && !renew(&a).unwrap());
        assert_eq!(read("cache/types/skald/menu/init.luau"), menu);
        fs::remove_dir_all(dir).ok();
    }
    #[test]
    fn settings_of_somebody_stay_as_they_are() {
        let new = "{ \"aliases\": { \"skald\": \"./cache/types/skald\" }, \"languageMode\": \"nonstrict\" }";
        for (known, ours) in [
            ("{ \"aliases\": {} }", true),
            (new, true),
            ("{ \"languageMode\": \"strict\" }", false),
            ("{ \"aliases\": {}, \"globals\": [] }", false),
            ("not json", false),
        ] {
            assert_eq!(is_ours(known, new), ours, "{known}");
        }
    }
}
