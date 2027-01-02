use super::{Packages, order::Order, work::One};
use crate::{
    editor::Cx,
    files::size_text,
    projects::settings::note,
    theme::{self, icons, widgets},
};
use egui::{Frame, Margin, Ui};
use std::path::Path;

const FREE: &str = " takes it";

pub fn is_free(one: &One) -> bool {
    one.newer.ends_with(FREE)
}
fn title(one: &One) -> String {
    format!("{} {}", one.name, one.version).trim_end().into()
}
fn source(one: &One) -> String {
    let by = if one.by.is_empty() { String::new() } else { format!("By {}. ", one.by) };
    let from = match one.from.as_str() {
        "folder" => return "A folder of yours".into(),
        "skald" | "" if one.official => return "Made by Skald".into(),
        "skald" | "" => "From the list of Skald".into(),
        from => match from.strip_prefix("git ") {
            Some(address) => format!("From {address}. Nobody at Skald has looked at it"),
            None => format!("From your list '{from}'. Nobody at Skald has looked at it"),
        },
    };
    by + &from
}
fn brings(one: &One) -> String {
    let some = one.brings.iter().filter(|(_, n)| **n > 0);
    let count = |(what, n): (&String, &u32)| match n {
        1 => format!("1 {}", what.strip_suffix('s').unwrap_or(what)),
        _ => format!("{n} {what}"),
    };
    let all: Vec<String> = some.map(count).collect();
    let all = if all.is_empty() { "nothing a game could use".into() } else { all.join(", ") };
    format!("Brings {all}, {}", size_text(one.bytes))
}
fn licence(one: &One) -> String {
    if one.licence.is_empty() {
        return "No licence is given. Ask who made it before you pass your game on".into();
    }
    format!("Licence {}", one.licence)
}
fn uses(one: &One) -> Option<String> {
    let all: Vec<&str> = one.uses.iter().map(String::as_str).collect();
    match all[..] {
        [] => None,
        ["network"] => Some("Uses the network: it may talk to other computers".into()),
        _ => Some(format!("Uses {}", all.join(", "))),
    }
}
pub fn card(ui: &mut Ui, one: &One) {
    let frame = Frame::new().fill(theme::well()).corner_radius(8).inner_margin(Margin::same(8));
    ui.add_space(4.0);
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.label(theme::strong(&title(one)).size(13.0).color(theme::bright()));
        if !one.because.is_empty() {
            note(ui, theme::weak(), &format!("It comes along: {}", one.because));
        }
        note(ui, if one.official { theme::text() } else { theme::warn() }, &source(one));
        note(ui, theme::text(), &brings(one));
        match uses(one) {
            Some(uses) => note(ui, theme::warn(), &uses),
            None => note(ui, theme::text(), "Uses nothing outside the game"),
        }
        if !one.native.is_empty() {
            note(ui, theme::text(), &format!("Switches on in the engine: {}", one.native.join(", ")));
        }
        note(ui, theme::text(), &licence(one));
    });
}

impl Packages {
    pub fn row(&mut self, ui: &mut Ui, one: &One, of: &str, inside: impl FnOnce(&mut Self, &mut Ui)) {
        let key = format!("{of} {}", one.name);
        let open = self.open == key;
        let about = if one.about.is_empty() { source(one) } else { one.about.clone() };
        if widgets::pair(ui, &title(one), &about, open).on_hover_text(&about).clicked() {
            self.open = if open { String::new() } else { key.clone() };
        }
        if open {
            ui.indent(key, |ui| inside(self, ui));
            ui.add_space(6.0);
        }
    }
    pub fn folder(&mut self, ui: &mut Ui, cx: &mut Cx, one: &One) {
        let dir = Path::new(&one.folder);
        let read = dir.join("README.md");
        ui.horizontal(|ui| {
            if read.is_file() && ui.link("How to use it").clicked() {
                self.turn_to(&read.to_string_lossy());
            }
            if !one.folder.is_empty() && ui.link("Open its folder").on_hover_text(&one.folder).clicked() {
                cx.ed.show_path(dir);
            }
        });
    }
    pub fn of_game(&mut self, ui: &mut Ui, cx: &mut Cx, one: &One) {
        note(ui, theme::weak(), &source(one));
        if !one.needed_by.is_empty() {
            note(ui, theme::weak(), &format!("Needed by {}", one.needed_by.join(", ")));
        }
        self.folder(ui, cx, one);
        let newer = one.newer.split_once(" exists, ");
        if let Some((version, why)) = newer {
            let text = if is_free(one) { format!("{version} is there") } else { format!("{version} is there, {why}") };
            note(ui, theme::text(), &text);
        }
        ui.horizontal_wrapped(|ui| {
            if newer.is_some() && is_free(one) && self.button(ui, "Take the new version") {
                self.wish(Order::new("update", &one.name));
            }
            if newer.is_some() && !is_free(one) && self.button(ui, "Try the new version") {
                self.wish(Order::new("update", &one.name).with("--major"));
            }
            if one.from != "folder" && !one.folder.is_empty() && self.button(ui, "Make it mine to change") {
                self.wish(Order::new("own", &one.name));
            }
            if one.asked.is_some() && self.button(ui, &format!("{}  Remove", icons::TRASH)) {
                self.wish(Order::new("remove", &one.name));
            }
        });
    }
    pub fn hit(&mut self, ui: &mut Ui, one: &One) {
        let ink = if one.official { theme::weak() } else { theme::warn() };
        note(ui, ink, &source(one));
        note(ui, theme::weak(), &licence(one));
        if one.in_game {
            return note(ui, theme::good(), "It is in the game");
        }
        if !one.why_not.is_empty() {
            return note(ui, theme::warn(), &one.why_not);
        }
        if self.button(ui, "Take it into the game") {
            let order = Order::new("add", &one.name);
            self.wish(if one.from.is_empty() { order } else { order.with("--from").with(&one.from) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_says_where_it_comes_from_in_words() {
        let one = |from: &str| One { by: "Mira".into(), from: from.into(), ..One::default() };
        assert_eq!(source(&one("folder")), "A folder of yours");
        assert_eq!(source(&one("skald")), "By Mira. From the list of Skald");
        assert_eq!(
            source(&one("git https://x/fog v1")),
            "By Mira. From https://x/fog v1. Nobody at Skald has looked at it"
        );
        let mut fog = one("");
        fog.brings.extend([("models".to_string(), 0), ("scripts".to_string(), 1), ("sounds".to_string(), 2)]);
        fog.bytes = 900;
        assert_eq!(brings(&fog), "Brings 1 script, 2 sounds, 900 bytes");
        assert_eq!(uses(&fog), None);
    }
}
