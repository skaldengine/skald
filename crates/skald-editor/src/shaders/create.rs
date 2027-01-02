use super::nodes;
use crate::{
    action::Action,
    editor::Cx,
    prompt::Prompt,
    theme::{self, icons},
    toast::Tone,
};
use egui::{RichText, ScrollArea, Ui};
use skald_edit::begin::{Wish, begin, shader};
use skald_start::shaders::{READY, about};

pub const ACTIONS: &[Action] = &[
    Action::new("shader.new", "New shader …", "", |cx| ask(cx, ("", "surface")))
        .icon(icons::GRAPHICS_CARD)
        .menu("Create"),
    Action::new("shader.nodes", "New shader with nodes …", "", |cx| ask(cx, ("", NODES)))
        .icon(icons::TREE_STRUCTURE)
        .menu("Create"),
];

pub type Start = (&'static str, &'static str);

const NODES: &str = "nodes";
const BLANK: [(&str, &str, &str); 6] = [
    ("Surface of a thing", icons::PALETTE, "surface"),
    ("Decal", icons::STICKER, "decal"),
    ("Water", icons::WAVES, "water"),
    ("Particles", icons::SPARKLE, "particles"),
    ("The whole picture", icons::FRAME_CORNERS, "picture"),
    ("The light", icons::SUN, "light"),
];

pub fn menu(ui: &mut Ui, cx: &mut Cx) {
    let r = ui.menu_button(theme::icon(icons::PLUS), |ui| {
        ui.set_min_width(230.0);
        for (title, icon, kind) in BLANK {
            if ui.button(format!("{icon}   {title}")).clicked() {
                ask(cx, ("", kind));
                ui.close();
            }
        }
        let b = ui.button(format!("{}   Surface, drawn with nodes", icons::TREE_STRUCTURE));
        if b.on_hover_text("Connect boxes, the text comes from them").clicked() {
            ask(cx, ("", NODES));
            ui.close();
        }
        ui.separator();
        ui.label(RichText::new("Ready to take along").size(11.5).color(theme::faint()));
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
    let name = match shader::name(name) {
        Ok(name) => name,
        Err(e) => return cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
    };
    let file = format!("shaders/{name}.slang");
    if cx.ed.docs.p.has(&file) {
        cx.ed.toasts.add(Tone::Bad, format!("There already is a shader called {name}"));
        cx.ed.open_shader(&file, None);
        return;
    }
    let (old, start) = cx.ed.shaders.start;
    let done = cx.ed.edit(&format!("New shader {name}"), |p| match (old, start) {
        ("", NODES) => nodes::create(p, &name),
        ("", kind) => {
            let like = Some(kind).filter(|k| !k.is_empty());
            begin(p, "shader", &name, &Wish { like, scene: None }).map(drop)
        }
        _ => {
            p.create(&file)?;
            p.set_text(&file, &shader::named(start, old, &name))
        }
    });
    if done.is_some() {
        cx.ed.open_shader(&file, None);
    }
}
#[test]
fn a_new_shader_answers_to_its_name() {
    assert_eq!(shader::name(" Old Ice.slang ").unwrap(), "old_ice");
    assert!(shader::name("höhle").is_err() && shader::name(" ").is_err());
    assert_eq!(BLANK.map(|b| b.2), shader::BLANK.map(|b| b.0));
    for (title, _, kind) in BLANK {
        let t = shader::named(shader::text(kind).unwrap(), "", "old_ice");
        assert!(!t.contains("NAME") && t.contains("struct Values {"), "{title}");
        let used = skald_start::shaders::usage(&t);
        assert_eq!(used.len(), 1, "{title}");
        assert_eq!(used[0].1["shader"].as_str(), Some("old_ice"), "{title}");
    }
    let life = READY.iter().find(|r| r.0 == "life").unwrap().1;
    let t = shader::named(life, "life", "moss");
    assert!(t.contains("shader = \"moss\"") && t.contains("name = \"life\"") && t.contains("Grid life;"));
}
