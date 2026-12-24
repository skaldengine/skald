//! Neue Szenen anlegen: eine Datei mit Boden und Licht, dazu das Skript, das jede Szene braucht.
use crate::{
    action::Action,
    editor::{Ask, Cx},
    prompt::Prompt,
    theme::icons,
    toast::Tone,
};
use anyhow::{Context, Result, ensure};
use std::path::PathBuf;

pub const ACTIONS: &[Action] = &[
    Action::new("scene.script", "Open the script of the scene", "", |cx| {
        let at = format!("scripts/{}.luau", cx.ed.docs.scene);
        cx.ed.open_file(&at);
    })
    .icon(icons::FILE_CODE)
    .menu("File")
    .when(|cx| !cx.ed.docs.scene.is_empty()),
    Action::new("scene.copy", "Copy this scene …", "", |cx| {
        let now = &cx.ed.docs.scene;
        let hint = format!("Name of the copy of {now}, with its files and its script as you see them now");
        cx.ed.prompt = Some(Prompt::new("Copy this scene", &hint, &format!("{now}_copy"), copy));
    })
    .icon(icons::COPY_SIMPLE)
    .menu("File")
    .when(|cx| !cx.ed.docs.scene.is_empty()),
];

const SCENE: &str = r#"# {title}

[env]
exposure = 1.0

[camera]
pos = [7, 4, 10]
target = [0, 1, 0]

[[light]]
name = "key"
pos = [4, 5, 3]
color = [1, 0.82, 0.62]
power = 30
range = 30
"#;
const SCRIPT: &str = r#"-- {title}

function start()
end

function tick(dt)
end
"#;

/// Aus der Frage nach dem Namen
pub fn create(cx: &mut Cx, name: &str) {
    let r = write(cx, name.trim());
    show(cx, name, r);
}
fn copy(cx: &mut Cx, name: &str) {
    let r = twice(cx, name.trim());
    show(cx, name, r);
}
fn show(cx: &mut Cx, name: &str, r: Result<()>) {
    match r {
        Ok(()) => cx.ed.ask(Ask::Scene(name.trim().into())),
        Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
    }
}
/// Ordner des Spiels, wenn dort noch eine Szene dieses Namens Platz hat
fn free(cx: &Cx, name: &str) -> Result<PathBuf> {
    let fits = !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    ensure!(fits, "A scene name has only small letters, digits and _, it is also its file name");
    let dir = cx.ed.root.game(&cx.ed.game);
    let there = dir.join(format!("scenes/{name}.toml")).exists() || dir.join(format!("scenes/{name}")).exists();
    ensure!(!there, "There is already a scene '{name}'");
    Ok(dir)
}
/// Alle Dateien der offenen Szene und ihr Skript, auch was daran noch nicht gespeichert ist
fn twice(cx: &Cx, name: &str) -> Result<()> {
    let (dir, p) = (free(cx, name)?, &cx.ed.docs.p);
    let old = &cx.ed.docs.scene;
    let (from, to) = (format!("scripts/{old}.luau"), dir.join(format!("scripts/{name}.luau")));
    if !to.exists() {
        let own = p.text(&from).map(Ok).unwrap_or_else(|| std::fs::read_to_string(dir.join(&from)));
        crate::files::write(&to, own.with_context(|| format!("{from} cannot be read"))?.as_bytes())?;
    }
    // Die Hauptdatei zuletzt: Vorher ist die Kopie keine Szene
    for f in p.scene_files(old).iter().rev() {
        let to = renamed(f, old, name).with_context(|| format!("{f} does not belong to the scene {old}"))?;
        crate::files::write(&dir.join(to), p.text(f).unwrap_or_default().as_bytes())?;
    }
    Ok(())
}
/// `scenes/a/rocks.toml` → `scenes/b/rocks.toml`
fn renamed(file: &str, old: &str, new: &str) -> Option<String> {
    let rest = file.strip_prefix("scenes/")?.strip_prefix(old)?;
    Some(format!("scenes/{new}{rest}"))
}
fn write(cx: &Cx, name: &str) -> Result<()> {
    let dir = free(cx, name)?;
    let (scene, script) = (dir.join(format!("scenes/{name}.toml")), dir.join(format!("scripts/{name}.luau")));
    if !script.exists() {
        crate::files::write(&script, SCRIPT.replace("{title}", name).as_bytes())?;
    }
    crate::files::write(&scene, SCENE.replace("{title}", name).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_copy_takes_its_folder_along() {
        assert_eq!(renamed("scenes/mill.toml", "mill", "barn").unwrap(), "scenes/barn.toml");
        assert_eq!(renamed("scenes/mill/wood.toml", "mill", "barn").unwrap(), "scenes/barn/wood.toml");
        assert_eq!(renamed("prefabs/mill.toml", "mill", "barn"), None);
    }
}
