//! Bereich „Project“: Titel, Szenen, Teile, Symbol und Fenster des Spiels, und das fertige Spiel. Die Werte stehen in
//! `game.toml` und unter `[defaults]` in `settings.toml`, alles andere darin zeigt der Bereich „Files“.
mod kind;
mod quality;
mod scenes;

use crate::named::Named;
use crate::{
    action::Action,
    build,
    editor::Cx,
    inspector::{
        form::{self, Change},
        hints::Hint,
        schema::rows,
        value,
    },
    panel::{Home, Panel, PanelInfo},
    pictures, player,
    theme::{self, ROW, icons, strong, widgets},
};
use anyhow::Result;
use egui::{CornerRadius, Label, RichText, ScrollArea, Sense, Ui, vec2};
use serde_json::{Value, json};
use skald_edit::{Project, ThingId};
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub const PANEL: PanelInfo = PanelInfo {
    id: "project",
    title: "Project",
    icon: icons::BRIEFCASE,
    help: "Title, scenes, parts, icon and window of the game, and the finished game for players",
    home: Home::Hidden,
    // Sie stehen in `commands::LISTS`, damit das Beenden im Menü das Letzte bleibt
    actions: &[],
    make: || Box::new(Settings::default()),
};
pub const ACTIONS: &[Action] = &[
    Action::new("project.settings", "Project settings", "", |cx| cx.ed.show.push("project".into()))
        .icon(icons::BRIEFCASE)
        .menu("File")
        .gap(),
    build::CHECK,
    build::BUILD,
    Action::new("project.folder", "Show the project folder", "", |cx| {
        let dir = cx.ed.root.game(&cx.ed.game);
        cx.ed.show_path(&dir);
    })
    .icon(icons::FOLDER_OPEN)
    .menu("File"),
];
pub const FILE: &str = "game.toml";
/// So klein darf ein Symbol sein, wie bei `skald build`
const EDGE: u32 = 256;
const MODES: [&str; 3] = ["borderless", "exclusive", "window"];
const SIZES: [&str; 8] = ["auto", "960x540", "1280x720", "1280x800", "1600x900", "1920x1080", "2560x1440", "3840x2160"];

/// Was im Ordner liegt, alle paar Sekunden neu
#[derive(Default)]
struct Settings {
    read: Option<Instant>,
    scenes: Vec<String>,
    made: kind::Made,
    quality: quality::Quality,
    /// Bilder neben der `game.toml` mit ihrer Größe
    pictures: Vec<(String, [u32; 2])>,
}
impl Panel for Settings {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.read.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
            self.look(cx);
        }
        let Some(root) = cx.ed.docs.p.root(FILE) else {
            return widgets::empty(ui, icons::BRIEFCASE, "game.toml cannot be read", "The console says why");
        };
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            head(ui, "Game");
            let own = vec![
                ("title", "Title", "", Hint::Auto, json!(""), "Name of the window and of the finished program"),
                ("version", "Version", "", Hint::Auto, json!(""), "As players see it, for example 1.0.2"),
            ];
            rows("", own).iter().for_each(|f| form::row(ui, cx, &[root.into()], f));
            speed(ui, cx, root);
            head(ui, "Scenes");
            scenes::ui(ui, cx, &self.scenes);
            head(ui, "Kind of game");
            self.made.ui(ui, cx);
            head(ui, "Icon");
            self.icon(ui, cx);
            head(ui, "Window");
            window(ui, cx);
            self.quality.ui(ui, cx);
            head(ui, "Finished game");
            build::short(ui, cx);
            ui.add_space(14.0);
            if ui.link(format!("{}  Everything else in game.toml", icons::FILE_TEXT)).clicked() {
                cx.ed.open_data(FILE);
            }
        });
    }
}
impl Settings {
    fn look(&mut self, cx: &mut Cx) {
        self.read = Some(Instant::now());
        if let Err(e) = cx.ed.docs.p.open(FILE) {
            log::warn!("{e:#}");
        }
        let dir = cx.ed.root.game(&cx.ed.game);
        if dir.join(player::OPTIONS).is_file()
            && let Err(e) = cx.ed.docs.p.open(player::OPTIONS)
        {
            log::warn!("{e:#}");
        }
        self.scenes = names(&dir.join("scenes"), &["toml"]);
        self.scenes.iter_mut().for_each(|s| s.truncate(s.len() - ".toml".len()));
        self.made = kind::Made::look(cx);
        let all = names(&dir, &["png", "jpg", "jpeg"]).into_iter();
        self.pictures = all.filter_map(|n| edges(&dir.join(&n)).map(|z| (n, z))).collect();
    }
    fn icon(&self, ui: &mut Ui, cx: &mut Cx) {
        let p = &cx.ed.docs.p;
        let now = p.table(FILE, "build").and_then(|t| p.get(t, "icon")).and_then(|v| v.as_str().map(String::from));
        let now = now.unwrap_or_default();
        let fit = |z: &[u32; 2]| z[0] == z[1] && z[0] >= EDGE;
        let mut all = vec![""];
        all.extend(self.pictures.iter().filter(|p| fit(&p.1)).map(|p| p.0.as_str()));
        if !all.contains(&now.as_str()) {
            all.push(&now);
        }
        let help = "Of the finished program. Without one it has the raven of Skald";
        if let Some(n) = choice(ui, "Picture", help, &all, &now) {
            cx.ed.edit("Icon of the game", |p| set_icon(p, n));
        }
        let dir = cx.ed.root.game(&cx.ed.game);
        if now.is_empty() {
            if all.len() == 1 {
                let t = "Put a square PNG or JPG of at least 256×256 pixels next to game.toml, then choose it here";
                note(ui, theme::WEAK, t);
            }
            return;
        }
        let path = dir.join(&now);
        // Auch ein Bild aus einem Unterordner ist erlaubt, es steht dann nur nicht in der Liste
        let size = self.pictures.iter().find(|p| p.0 == now).map(|p| p.1).or_else(|| edges(&path));
        match size {
            None => note(ui, theme::BAD, &format!("{now} is missing or is not a picture")),
            Some(z) if !fit(&z) => {
                let t = format!("{now} has {}×{} pixels, it has to be square and at least 256×256", z[0], z[1]);
                note(ui, theme::BAD, &t);
            }
            Some(_) => {
                let (r, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
                if let Some(t) = cx.ed.pictures.get(ui.ctx(), &path, EDGE) {
                    pictures::cover_round(ui, &t, r.shrink(4.0), CornerRadius::same(6));
                }
            }
        }
    }
}
/// Bilder in der Sekunde, und was beim Start geladen wird
fn speed(ui: &mut Ui, cx: &mut Cx, root: ThingId) {
    let p = &cx.ed.docs.p;
    let fps = p.get(root, "fps").and_then(|v| v.as_u64()).unwrap_or(60).to_string();
    let load = p.get(root, "load").and_then(|v| v.as_str().map(String::from)).unwrap_or("all".into());
    let mut all = vec!["30", "60", "90", "120", "144"];
    if !all.contains(&fps.as_str()) {
        all.push(&fps);
    }
    let help = "What the engine aims for, the automatic resolution follows it";
    let n = choice(ui, "Pictures per second", help, &all, &fps).and_then(|s| s.parse::<u32>().ok());
    if let Some(n) = n {
        cx.ed.edit("Pictures per second", |p| p.set(root, "fps", json!(n)));
    }
    let help =
        "all: every scene at the start, changes are immediate. scene: only what the scene needs, for large games";
    if let Some(l) = choice(ui, "Load", help, &["all", "scene"], &load) {
        cx.ed.edit("Loading", |p| p.set(root, "load", json!(l)));
    }
}
/// Gilt, bis der Spieler es im Menü ändert
fn window(ui: &mut Ui, cx: &mut Cx) {
    let get = |k: &str, or: &str| {
        let v = player::chosen(&cx.ed.docs.p, k);
        v.and_then(|v| v.as_str().map(String::from)).unwrap_or(or.into())
    };
    let (mode, size) = (get("display.mode", MODES[0]), get("display.resolution", SIZES[0]));
    let mut new = None;
    if let Some(m) = choice(ui, "Begins as", "A window, or the whole screen", &MODES, &mode) {
        new = Some(("display.mode", m.to_string(), MODES[0]));
    }
    let mut all = SIZES.to_vec();
    if !all.contains(&size.as_str()) {
        all.push(&size);
    }
    let help = "Width and height in pixels. auto: as large as the screen, a window has 1600x900";
    if let Some(s) = choice(ui, "Size", help, &all, &size) {
        new = Some(("display.resolution", s.to_string(), SIZES[0]));
    }
    if let Some((key, v, usual)) = new {
        let v = (v != usual).then(|| json!(v));
        cx.ed.edit("Window of the game", |p| player::choose(p, key, v));
    }
    note(ui, theme::WEAK, "Players can change both in the menu of the game. While you develop it stays a window");
}
pub fn set_build(p: &mut Project, key: &str, value: Option<Value>) -> Result<()> {
    match (p.table(FILE, "build"), value) {
        (Some(t), Some(v)) => p.set(t, key, v),
        (Some(t), None) => p.unset(t, key),
        (None, Some(v)) => p.add_table(FILE, "build", false, json!({ key: v })).map(drop),
        (None, None) => Ok(()),
    }
}
fn set_icon(p: &mut Project, name: &str) -> Result<()> {
    set_build(p, "icon", Some(name).filter(|n| !n.is_empty()).map(|n| json!(n)))
}
pub fn head(ui: &mut Ui, t: &str) {
    ui.add_space(10.0);
    ui.label(strong(t).size(13.5).color(theme::BRIGHT));
    ui.add_space(3.0);
}
pub fn note(ui: &mut Ui, ink: egui::Color32, t: &str) {
    ui.add(Label::new(RichText::new(t).size(11.5).color(ink)).wrap());
}
/// Zeile wie im Inspektor, mit einer Auswahl. Rückgabe: was jemand gewählt hat
pub fn choice<'a>(ui: &mut Ui, title: &str, help: &str, all: &[&'a str], now: &str) -> Option<&'a str> {
    let left = (ui.available_width() * form::LEFT).clamp(76.0, 190.0);
    let hit = ui.push_id(title, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let (r, resp) = ui.allocate_exact_size(vec2(left, ROW), Sense::hover());
            let name = widgets::cut(ui, title, 12.0, theme::BRIGHT, left - 14.0);
            ui.painter().galley(r.left_center() + vec2(10.0, -name.size().y / 2.0), name, theme::BRIGHT);
            resp.says(title);
            let label = resp.on_hover_text(help).id;
            ui.label_inputs_by(label, |ui| value::choice(ui, all, now, true))
        })
        .inner
    });
    let Some(Change::All(v)) = hit.inner else { return None };
    all.iter().copied().find(|a| v.as_str() == Some(*a))
}
/// Dateien eines Ordners mit einer dieser Endungen, nach dem Alphabet
fn names(dir: &Path, ends: &[&str]) -> Vec<String> {
    let all = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.path());
    let fits = |p: &std::path::PathBuf| p.extension().and_then(|e| e.to_str()).is_some_and(|e| ends.contains(&e));
    let mut all: Vec<String> = all.filter(fits).filter_map(|p| Some(p.file_name()?.to_str()?.to_string())).collect();
    all.sort();
    all
}
/// Breite und Höhe, nur aus dem Anfang der Datei
fn edges(p: &Path) -> Option<[u32; 2]> {
    image::image_dimensions(p).ok().map(|(w, h)| [w, h])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icon_and_window_are_written_where_the_engine_reads_them() {
        let d = std::env::temp_dir().join(format!("skald-project-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(FILE), "title = \"A\"\nstart = \"a\"\n").unwrap();
        let mut p = Project::new(&d);
        p.open(FILE).unwrap();
        set_icon(&mut p, "").unwrap();
        set_icon(&mut p, "icon.png").unwrap();
        let info: skald_core::assets::GameInfo = toml::from_str(&p.text(FILE).unwrap()).unwrap();
        assert_eq!(info.build.icon, "icon.png");
        set_icon(&mut p, "").unwrap();
        assert!(!p.text(FILE).unwrap().contains("icon"));
        set_build(&mut p, "split", None).unwrap();
        set_build(&mut p, "split", Some(json!("kinds"))).unwrap();
        set_build(&mut p, "textures", Some(json!(2048))).unwrap();
        let info: skald_core::assets::GameInfo = toml::from_str(&p.text(FILE).unwrap()).unwrap();
        assert_eq!((info.build.split, info.build.textures.0), (skald_core::assets::Split::Kinds, Some(2048)));
        player::choose(&mut p, "display.mode", None).unwrap();
        player::choose(&mut p, "display.mode", Some(json!("window"))).unwrap();
        player::choose(&mut p, "display.resolution", Some(json!("1280x720"))).unwrap();
        let s = skald_core::settings::Settings::of_text("", &p.text(player::OPTIONS).unwrap()).unwrap();
        assert_eq!((s.get("display.mode").text(), s.get("display.resolution").text()), ("window", "1280x720"));
        assert_eq!(player::chosen(&p, "display.mode"), Some(json!("window")));
        player::choose(&mut p, "display.mode", None).unwrap();
        assert_eq!(player::chosen(&p, "display.mode"), None);
        std::fs::remove_dir_all(d).ok();
    }
}
