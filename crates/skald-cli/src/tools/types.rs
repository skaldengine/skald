use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_core::{
    assets::Assets,
    files::Workspace,
    script::{aliases, types},
};
use std::{fs, path::Path};

const FILE: &str = "types/skald.d.luau";
const ALIASES: &str = ".luaurc";

pub fn run(root: &Workspace, game: &str) -> Result<Value> {
    let a = Assets::open(root, game)?;
    let changed = write(&a)?;
    Ok(json!({
        "file": a.game.join(FILE),
        "changed": changed,
        "next": format!(
            "In VS Code install the extension 'Luau Language Server' and add to .vscode/settings.json: \
             \"luau-lsp.platform.type\": \"standard\", \"luau-lsp.types.definitionFiles\": [\"{FILE}\"]. \
             'skald dev' keeps the file up to date from now on"
        ),
    }))
}
pub fn renew(a: &Assets) -> Result<bool> {
    if a.game.join(FILE).is_file() { write(a) } else { Ok(false) }
}
fn write(a: &Assets) -> Result<bool> {
    let new = put(&a.game.join(FILE), &types(&a.packs)?)?;
    let at = a.game.join(ALIASES);
    let known = fs::read_to_string(&at).ok();
    let own = known.as_ref().is_none_or(|t| is_ours(t));
    let more = !a.packs.list.is_empty() || known.is_some();
    Ok(new | (own && more && put(&at, &aliases(&a.packs))?))
}
fn is_ours(text: &str) -> bool {
    let all: Option<serde_json::Map<String, Value>> = serde_json::from_str(text).ok();
    all.is_some_and(|m| m.keys().all(|k| k == "aliases"))
}
fn put(at: &Path, text: &str) -> Result<bool> {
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
        let a = Assets::open(&root, &game).unwrap();
        assert!(!renew(&a).unwrap() && !dir.join("types").exists());
        assert_eq!(run(&root, &game).unwrap()["changed"], true);
        assert_eq!(run(&root, &game).unwrap()["changed"], false);
        let own = "local Lamp = component({ power = 3 })\nreturn Lamp\n";
        fs::write(dir.join("scripts/components/lamp.luau"), own).unwrap();
        assert!(renew(&a).unwrap());
        let text = fs::read_to_string(dir.join(FILE)).unwrap();
        assert!(text.contains("export type Lamp = {") && text.contains("    power: number,"));
        assert!(!dir.join(ALIASES).exists());
        fs::remove_dir_all(dir).ok();
    }
}
