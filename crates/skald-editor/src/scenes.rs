use crate::{
    action::Action,
    editor::{Ask, Cx},
    naming::{self, Way},
    theme::icons,
    toast::Tone,
};
use anyhow::{Result, ensure};
use skald_edit::Named;
use std::path::PathBuf;

pub const ACTIONS: &[Action] = &[
    Action::new("scene.script", "Open the script of the scene", "", |cx| {
        let at = format!("scripts/{}.luau", cx.ed.docs.scene);
        crate::code::go(cx, &at);
    })
    .icon(icons::FILE_CODE)
    .menu("File")
    .when(|cx| !cx.ed.docs.scene.is_empty()),
    Action::new("scene.rename", "Rename this scene …", "", |cx| ask(cx, Way::Rename))
        .icon(icons::TEXTBOX)
        .menu("File")
        .when(open),
    Action::new("scene.copy", "Copy this scene …", "", |cx| ask(cx, Way::Copy))
        .icon(icons::COPY_SIMPLE)
        .menu("File")
        .when(open),
    Action::new("scene.delete", "Delete this scene …", "", |cx| ask(cx, Way::Delete))
        .icon(icons::TRASH)
        .menu("File")
        .when(open),
];

fn open(cx: &Cx) -> bool {
    !cx.ed.docs.scene.is_empty() && !cx.ed.play.on()
}
fn ask(cx: &mut Cx, way: Way) {
    let now = cx.ed.docs.scene.clone();
    naming::open(cx, Named::Scene, &now, way);
}

pub fn create(cx: &mut Cx, name: &str) {
    match write(cx, name.trim()) {
        Ok(()) => cx.ed.ask(Ask::Scene(name.trim().into())),
        Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
    }
}
fn free(cx: &Cx, name: &str) -> Result<PathBuf> {
    let fits = !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    ensure!(fits, "A scene name has only small letters, digits and _, it is also its file name");
    let dir = cx.ed.root.game(&cx.ed.game);
    let there = dir.join(format!("scenes/{name}.toml")).exists() || dir.join(format!("scenes/{name}")).exists();
    ensure!(!there, "There is already a scene '{name}'");
    Ok(dir)
}
fn write(cx: &Cx, name: &str) -> Result<()> {
    let dir = free(cx, name)?;
    let game = std::fs::read_to_string(dir.join("game.toml")).unwrap_or_default();
    let [scene_text, script_text] = skald_edit::scene_texts(name, &game);
    let (scene, script) = (dir.join(format!("scenes/{name}.toml")), dir.join(format!("scripts/{name}.luau")));
    if !script.exists() {
        crate::files::write(&script, script_text.as_bytes())?;
    }
    crate::files::write(&scene, scene_text.as_bytes())
}
