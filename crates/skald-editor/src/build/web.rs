use super::{
    Builds, idle,
    work::{Built, WEB, Work, begin},
};
use crate::{
    action::Action,
    editor::Cx,
    projects::settings::note,
    theme::{self, icons},
};
use egui::Ui;
use serde_json::Value;
use std::path::Path;

pub const PAGE: Action = Action::new("project.web", "Build the web page", "", |cx| {
    cx.ed.projects.build.target = WEB;
    begin(cx, Work::Build(WEB));
})
.icon(icons::GLOBE)
.when(idle);
pub const TRY: Action = Action::new("project.browser", "Try it in the browser", "", |cx| {
    cx.ed.projects.build.target = WEB;
    begin(cx, Work::Browser);
})
.icon(icons::GLOBE)
.when(|cx| cx.ed.projects.build.served.is_none());

const PLACES: [&str; 2] = ["player/web", "cache/web/player"];

pub fn missing(home: &Path) -> Option<String> {
    let lists = PLACES.map(|p| home.join(p).join("player.json"));
    let Some(text) = lists.iter().find_map(|p| std::fs::read(p).ok()) else {
        return Some("The part of Skald that runs a game in a browser is not here, it should be in player/web beside \
                     the program. Nothing is loaded by itself: get the whole download of Skald again and unpack all of it"
            .into());
    };
    let own = env!("CARGO_PKG_VERSION");
    let list: Value = serde_json::from_slice(&text).unwrap_or_default();
    match list["skald"].as_str() {
        Some(v) if v == own => None,
        Some(v) => Some(format!(
            "The part of Skald that runs a game in a browser belongs to Skald {v}, and this is {own}. Unpack the whole \
             download of Skald again"
        )),
        None => Some("player.json of the part that runs a game in a browser cannot be read. Unpack Skald again".into()),
    }
}
pub fn possible(ui: &mut Ui, cx: &mut Cx) -> bool {
    if let Some(why) = missing(&cx.ed.root.home) {
        note(ui, theme::warn(), &why);
        return false;
    }
    if !cx.ed.look.flat {
        note(ui, theme::warn(), "The scene you have open is 3D. With a 3D scene in the game there is no page");
    }
    if ui.link("What works in a browser, and what does not").clicked() {
        cx.ed.explain("browser");
    }
    true
}
pub fn attempt(ui: &mut Ui, cx: &mut Cx, builds: &Builds, ready: bool) {
    let button = egui::Button::new(format!("{}  {}", icons::GLOBE, TRY.title));
    let hit = ui.add_enabled(ready && builds.served.is_none(), button);
    if hit.on_hover_text("Packs the saved files and opens them in your browser, only on this computer").clicked() {
        cx.ed.run(TRY.id);
    }
}
pub fn served(ui: &mut Ui, cx: &mut Cx, builds: &mut Builds) {
    let Some(job) = &builds.served else { return };
    let line = job.line();
    let at = address(&line);
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        match at {
            Some(at) => {
                drop(ui.label(format!("Your browser plays it at {at}. After a change, save and load the page again")))
            }
            None => drop(ui.label("Packing the game for your browser …")),
        }
        if ui.button("Stop the page").clicked() {
            builds.served = None;
            cx.ed.toasts.add(crate::toast::Tone::Info, "The page is no longer there");
        }
    });
}
pub fn upload(ui: &mut Ui, cx: &mut Cx, built: &Built) {
    let Some(zip) = &built.zip else { return };
    note(ui, theme::text(), &zip.display().to_string());
    let text = "Upload the file to a place for games such as itch.io, or put the folder on a web server of your own, \
                then send the address. A double click on index.html shows no game: a page has to come from a server. \
                To see it here, use Try it in the browser";
    note(ui, theme::weak(), text);
    if ui.link("More about the page").clicked() {
        cx.ed.explain("browser");
    }
}
fn address(line: &str) -> Option<&str> {
    let from = line.find("http://127.0.0.1:")?;
    line[from..].split([',', ' ']).next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_is_read_from_what_the_command_says() {
        let line = "The game is at http://127.0.0.1:8471/, only for this computer. Load the page again after a change.";
        assert_eq!(address(line), Some("http://127.0.0.1:8471/"));
        assert_eq!(address("Packing"), None);
    }
    #[test]
    fn a_missing_or_foreign_part_for_browsers_is_said_before() {
        let home = std::env::temp_dir().join(format!("skald_build_web_{}", std::process::id()));
        let list = home.join("player/web/player.json");
        std::fs::create_dir_all(list.parent().unwrap()).unwrap();
        assert!(missing(&home).unwrap().contains("not here"));
        let write = |v: &str| std::fs::write(&list, format!("{{\"skald\":\"{v}\",\"files\":[]}}")).unwrap();
        write("0.0.1");
        assert!(missing(&home).unwrap().contains("belongs to Skald 0.0.1"));
        write(env!("CARGO_PKG_VERSION"));
        assert_eq!(missing(&home), None);
        std::fs::remove_dir_all(home).unwrap();
    }
}
