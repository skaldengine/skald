//! Ein neuer Shader: eine Vorlage je Zweck, die schon etwas zeigt, oder ein fertiger zum Mitnehmen.
use super::nodes;
use crate::{
    action::Action,
    editor::Cx,
    prompt::Prompt,
    theme::{self, icons},
    toast::Tone,
};
use egui::{RichText, ScrollArea, Ui};
use skald_start::shaders::{READY, about};

pub const ACTIONS: &[Action] = &[
    Action::new("shader.new", "New shader …", "", |cx| ask(cx, ("", BLANK[0].2)))
        .icon(icons::GRAPHICS_CARD)
        .menu("Create"),
    Action::new("shader.nodes", "New shader with nodes …", "", |cx| ask(cx, ("", NODES)))
        .icon(icons::TREE_STRUCTURE)
        .menu("Create"),
];

/// Bisheriger Name und Text, womit der nächste beginnt
pub type Start = (&'static str, &'static str);

/// Steht für den Anfang aus Knoten, als Text gibt es ihn erst danach
const NODES: &str = "nodes";
/// Name, Zeichen und Text. NAME ist sein Name
const BLANK: [(&str, &str, &str); 6] = [
    ("Surface of a thing", icons::PALETTE, include_str!("blank/surface.slang")),
    ("Decal", icons::STICKER, include_str!("blank/decal.slang")),
    ("Water", icons::WAVES, include_str!("blank/water.slang")),
    ("Particles", icons::SPARKLE, include_str!("blank/particles.slang")),
    ("The whole picture", icons::FRAME_CORNERS, include_str!("blank/picture.slang")),
    ("The light", icons::SUN, include_str!("blank/light.slang")),
];

/// Knopf mit allem, womit man anfangen kann
pub fn menu(ui: &mut Ui, cx: &mut Cx) {
    let r = ui.menu_button(theme::icon(icons::PLUS), |ui| {
        ui.set_min_width(230.0);
        for (title, icon, text) in BLANK {
            if ui.button(format!("{icon}   {title}")).clicked() {
                ask(cx, ("", text));
                ui.close();
            }
        }
        let b = ui.button(format!("{}   Surface, drawn with nodes", icons::TREE_STRUCTURE));
        if b.on_hover_text("Connect boxes, the text comes from them").clicked() {
            ask(cx, ("", NODES));
            ui.close();
        }
        ui.separator();
        ui.label(RichText::new("Ready to take along").size(11.5).color(theme::FAINT));
        ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for (name, text) in READY {
                if ui.button(name.replace('_', " ")).on_hover_text(about(text)).clicked() {
                    ask(cx, (*name, *text));
                    ui.close();
                }
            }
        });
    });
    crate::named::Named::named(&r.response, egui::Role::Button, "New shader");
    r.response.on_hover_text("New shader");
}
fn ask(cx: &mut Cx, start: Start) {
    cx.ed.shaders.start = start;
    let hint = "Its file in shaders/. Materials and scenes call it so";
    cx.ed.prompt = Some(Prompt::new("New shader", hint, start.0, make));
}
fn make(cx: &mut Cx, name: &str) {
    let Some(name) = plain(name) else {
        let t = "The name of a shader may only have letters from a to z, digits and _. Choose another one";
        return cx.ed.toasts.add(Tone::Bad, t);
    };
    let file = format!("shaders/{name}.slang");
    if cx.ed.docs.p.has(&file) {
        cx.ed.toasts.add(Tone::Bad, format!("There already is a shader called {name}"));
        cx.ed.open_shader(&file, None);
        return;
    }
    let (old, text) = cx.ed.shaders.start;
    let from_nodes = text == NODES;
    let text = renamed(if text.is_empty() { BLANK[0].2 } else { text }, old, &name);
    let done = cx.ed.edit(&format!("New shader {name}"), |p| {
        if from_nodes {
            return nodes::create(p, &name);
        }
        p.create(&file)?;
        p.set_text(&file, &text)
    });
    if done.is_some() {
        cx.ed.open_shader(&file, None);
    }
}
fn plain(name: &str) -> Option<String> {
    let n = name.trim().trim_start_matches("shaders/").trim_end_matches(".slang");
    let n = n.to_lowercase().replace([' ', '-', '.'], "_");
    let fine = !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    fine.then_some(n)
}
/// Sein Kopf nennt ihn beim Namen. Speicher eines Schritts heißen oft wie der Shader, aber der Text liest sie so
fn renamed(text: &str, old: &str, new: &str) -> String {
    let text = text.replace("\r\n", "\n");
    if old.is_empty() {
        return text.replace("NAME", new);
    }
    let text = text.replace(&format!("shader = \"{old}\""), &format!("shader = \"{new}\""));
    text.replace(&format!("screen(\"{old}\""), &format!("screen(\"{new}\""))
}

#[test]
fn a_new_shader_answers_to_its_name() {
    assert_eq!(plain(" Old Ice.slang ").as_deref(), Some("old_ice"));
    assert_eq!((plain("höhle"), plain(" ")), (None, None));
    for (title, _, t) in BLANK {
        let t = renamed(t, "", "old_ice");
        assert!(!t.contains("NAME") && t.contains("struct Values {"), "{title}");
        // Der Kopf muss sich lesen lassen, danach richtet sich das Material
        let used = skald_start::shaders::usage(&t);
        assert_eq!(used.len(), 1, "{title}");
        assert_eq!(used[0].1["shader"].as_str(), Some("old_ice"), "{title}");
    }
    let life = READY.iter().find(|r| r.0 == "life").unwrap().1;
    let t = renamed(life, "life", "moss");
    assert!(t.contains("shader = \"moss\"") && t.contains("name = \"life\"") && t.contains("Grid life;"));
}
