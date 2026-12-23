//! Neue Szenen anlegen: eine Datei mit Boden und Licht, dazu das Skript, das jede Szene braucht.
use crate::{
    editor::{Ask, Cx},
    toast::Tone,
};
use anyhow::{Result, ensure};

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
    match write(cx, name.trim()) {
        Ok(()) => cx.ed.ask(Ask::Scene(name.trim().into())),
        Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
    }
}
fn write(cx: &Cx, name: &str) -> Result<()> {
    let fits = !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    ensure!(fits, "A scene name has only small letters, digits and _, it is also its file name");
    let dir = cx.ed.root.join("games").join(&cx.ed.game);
    let (scene, script) = (dir.join(format!("scenes/{name}.toml")), dir.join(format!("scripts/{name}.luau")));
    ensure!(!scene.exists(), "There is already a scene '{name}'");
    if !script.exists() {
        crate::files::write(&script, SCRIPT.replace("{title}", name).as_bytes())?;
    }
    crate::files::write(&scene, SCENE.replace("{title}", name).as_bytes())
}
