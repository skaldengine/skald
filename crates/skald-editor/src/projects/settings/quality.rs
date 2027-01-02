use super::{choice, note};
use crate::{
    editor::Cx,
    inspector::value::tidy,
    player::OPTIONS,
    theme::{self, icons, widgets},
};
use anyhow::Result;
use egui::Ui;
use serde_json::{Value, json};
use skald_core::settings::{Opt, Settings};
use skald_edit::{Project, ThingId};
use skald_render::PRESETS;
use std::sync::OnceLock;

const STEP: usize = 10;
const WHOLE: &str = "graphics.texture_memory";
const FOR: [&str; 2] = ["The whole game", "The open scene"];

pub struct Quality {
    level: usize,
    scene: bool,
}
impl Default for Quality {
    fn default() -> Self {
        Self { level: PRESETS.iter().position(|p| *p == "high").unwrap_or_default(), scene: false }
    }
}
impl Quality {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.add_space(8.0);
        if !widgets::section(ui, "What each quality means", icons::GAUGE, false, |_| {}) {
            return;
        }
        ui.add_space(4.0);
        let help = "A scene can differ from the game, for example with full reflections only on its wet road";
        if let Some(wide) = choice(ui, "For", help, &FOR, FOR[self.scene as usize]) {
            self.scene = wide == FOR[1];
        }
        let own_file = format!("scenes/{}.toml", cx.ed.docs.scene);
        let file = if self.scene { own_file.as_str() } else { OPTIONS };
        if self.scene && cx.ed.docs.p.table(file, "canvas").is_some() {
            return note(ui, theme::weak(), "These options do nothing in a 2D scene");
        }
        if let Some(level) = choice(ui, "Quality", "What a player chooses in the menu", &PRESETS, PRESETS[self.level]) {
            self.level = PRESETS.iter().position(|p| *p == level).unwrap_or(self.level);
        }
        let quality = PRESETS[self.level];
        for (option, values) in options().iter().filter(|(o, _)| !self.scene || o.key != WHOLE) {
            let engine = || option.presets[self.level].to_string();
            let usual = match self.scene {
                true => own(&cx.ed.docs.p, OPTIONS, quality, &option.key).map_or_else(engine, word) + " as in the game",
                false => engine() + " as usual",
            };
            let now = own(&cx.ed.docs.p, file, quality, &option.key).map(word).unwrap_or(usual.clone());
            let mut all = vec![usual.as_str()];
            all.extend(values.iter().map(String::as_str));
            if !all.contains(&now.as_str()) {
                all.push(&now);
            }
            let Some(new) = choice(ui, option.label.get("en"), option.help.get("en"), &all, &now) else { continue };
            let value = (new != usual).then(|| new.parse::<f64>().map_or_else(|_| json!(new), tidy));
            cx.ed.edit("What a quality means", |p| set(p, file, quality, &option.key, value));
        }
        let said = match self.scene {
            true => "Only in this scene, every other one keeps what the game says. What a player chose always counts",
            false => "Only for this game. A player still has the quality they chose",
        };
        note(ui, theme::weak(), said);
    }
}
fn options() -> &'static [(Opt, Vec<String>)] {
    static ALL: OnceLock<Vec<(Opt, Vec<String>)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let builtin = Settings::builtin();
        let all = builtin.catalog.list.iter().filter(|o| o.presets.len() == PRESETS.len());
        all.cloned()
            .map(|o| {
                let steps = |[a, b]: [f64; 2]| (a as i64..=b as i64).step_by(STEP).map(|n| n.to_string()).collect();
                let values = o.range.map_or_else(|| o.values.clone(), steps);
                (o, values)
            })
            .collect()
    })
}
fn word(v: Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), String::from)
}
fn path(quality: &str, key: &str) -> String {
    format!("{quality}.\"{key}\"")
}
fn tables(p: &Project, file: &str) -> Vec<ThingId> {
    p.list(file).into_iter().filter(|i| i.key == "presets").map(|i| i.id).collect()
}
fn own(p: &Project, file: &str, quality: &str, key: &str) -> Option<Value> {
    tables(p, file).into_iter().find_map(|t| p.get(t, &path(quality, key)))
}
fn set(p: &mut Project, file: &str, quality: &str, key: &str, value: Option<Value>) -> Result<()> {
    p.open_or_create(file)?;
    let at = path(quality, key);
    let all = tables(p, file);
    let holds = |what: &str| all.iter().copied().find(|t| p.get(*t, what).is_some());
    match (value, holds(&at).or_else(|| holds(quality)).or(all.first().copied())) {
        (Some(v), Some(t)) => p.set(t, &at, v),
        (Some(v), None) => p.add_table(file, &format!("presets.{quality}"), false, json!({ key: v })).map(drop),
        (None, Some(t)) if p.get(t, &at).is_some() => p.unset(t, &at),
        (None, _) => Ok(()),
    }
}

#[test]
fn a_quality_is_written_where_the_engine_reads_it() {
    let d = std::env::temp_dir().join(format!("skald-quality-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let mut p = Project::new(&d);
    let (light, fog) = ("graphics.indirect", "graphics.fog");
    set(&mut p, OPTIONS, "high", light, None).unwrap();
    set(&mut p, OPTIONS, "high", light, Some(json!("medium"))).unwrap();
    set(&mut p, OPTIONS, "low", fog, Some(json!("medium"))).unwrap();
    set(&mut p, OPTIONS, "high", fog, Some(json!("low"))).unwrap();
    set(&mut p, OPTIONS, "high", "graphics.texture_memory", Some(json!(60))).unwrap();
    let text = p.text(OPTIONS).unwrap();
    let all = Settings::of_text("", &text).unwrap().catalog.list.clone();
    let at = |key: &str, level: usize| all.iter().find(|o| o.key == key).unwrap().presets[level].to_string();
    assert_eq!([at(light, 2), at(fog, 0), at(fog, 2)], ["medium", "medium", "low"], "{text}");
    assert_eq!(at("graphics.texture_memory", 2), "60");
    set(&mut p, OPTIONS, "high", light, None).unwrap();
    assert_eq!((own(&p, OPTIONS, "high", light), own(&p, OPTIONS, "low", fog)), (None, Some(json!("medium"))));
    std::fs::remove_dir_all(d).ok();
}
#[test]
fn a_scene_says_it_in_its_own_file() {
    let d = std::env::temp_dir().join(format!("skald-quality-scene-{}", std::process::id()));
    std::fs::create_dir_all(d.join("scenes")).unwrap();
    let (file, mirror) = ("scenes/wood.toml", "graphics.reflections");
    std::fs::write(d.join(file), "[env]\nfog = 0.01\n\n[[object]]\nname = \"stone\"\n").unwrap();
    let mut p = Project::new(&d);
    set(&mut p, file, "high", mirror, Some(json!("medium"))).unwrap();
    set(&mut p, file, "low", mirror, Some(json!("off"))).unwrap();
    let text = p.text(file).unwrap();
    let head = skald_core::scene::SceneDesc::head_in(file, &text).unwrap();
    let mut s = Settings::builtin();
    s.enter("wood", &head.presets, false).unwrap();
    assert_eq!((s.get(mirror), s.with_preset("low").get(mirror)), ("medium".into(), "off".into()), "{text}");
    set(&mut p, file, "high", mirror, None).unwrap();
    assert_eq!(own(&p, file, "high", mirror), None);
    assert!(p.text(file).unwrap().contains("name = \"stone\"") && tables(&p, OPTIONS).is_empty());
    std::fs::remove_dir_all(d).ok();
}
