use super::{form::Change, hints::Hint, schema::Field, strict, value};
use crate::{asset::AssetKind, editor::Cx, theme};
use egui::{RichText, Ui};
use skald_edit::{Item, Value, json};
use skald_render::{Does, Given, Hook, OwnKind, OwnValue};

fn note(ui: &mut Ui, t: &str) {
    ui.label(RichText::new(t).size(12.0).color(theme::faint()));
}
fn step(cx: &Cx, items: &[Item]) -> Option<Hook> {
    let i = items.first().and_then(|i| cx.ed.docs.p.info(i.thing))?;
    match (i.file.split('/').next()?, i.key.as_str()) {
        ("scenes", "compute") => Some(Hook::Cell),
        ("scenes", "screen") => {
            let has = |k: &str| cx.ed.docs.p.get(items[0], k);
            let light = has("at").is_some_and(|v| v == "light");
            let draws = has("picture").is_some();
            Some(if draws {
                Hook::Draw
            } else if light {
                Hook::Light
            } else {
                Hook::Screen
            })
        }
        ("scenes" | "prefabs", "water") => Some(Hook::Water),
        ("effects", "emitter") => Some(Hook::Particle),
        _ => None,
    }
}
pub fn name(ui: &mut Ui, cx: &mut Cx, items: &[Item], now: &str, same: bool) -> Option<Change> {
    let hook = step(cx, items);
    let fits = |d: Does| hook.map_or(d.things() || d.decal, |h| h.has(d));
    let all: Vec<String> =
        cx.live.as_ref().map(|l| l.game.world.borrow().shaders(fits).cloned().collect()).unwrap_or_default();
    if all.is_empty() && now.is_empty() {
        note(ui, if cx.live.is_none() { "after loading" } else { "no file in shaders/ has the function for it" });
        return None;
    }
    let names: Vec<&str> = std::iter::once("").chain(all.iter().map(|s| s.as_str())).collect();
    value::choice(ui, &names, now, same)
}
fn set(v: &&OwnValue) -> bool {
    v.kind != OwnKind::Grid
}
pub fn of_material(ui: &mut Ui, cx: &mut Cx, items: &[Item], v: &Value) -> Option<Change> {
    let name = cx.ed.docs.p.info(items[0].thing).map(|i| i.key.clone()).unwrap_or_default();
    let own = step(cx, items).map(|_| cx.ed.docs.p.get(items[0], "shader").unwrap_or_default());
    let all = cx.live.as_ref().and_then(|l| {
        let w = l.game.world.borrow();
        let s = match &own {
            Some(s) => w.shader(s.as_str()?)?,
            None => w.shader_of(&name)?.0,
        };
        Some(s.values.iter().filter(set).map(|v| (v.clone(), v.given())).collect::<Vec<_>>())
    });
    match all {
        Some(all) => rows(ui, cx, items, v, &all),
        None => {
            note(ui, "needs a shader");
            None
        }
    }
}
pub fn of_thing(ui: &mut Ui, cx: &mut Cx, items: &[Item], v: &Value, sparks: bool) -> Option<Change> {
    let id = items.first().and_then(|i| cx.ed.part_ids().into_iter().chain(cx.ed.docs.map.ids(*i)).next());
    let mut all: Vec<(OwnValue, Given)> = vec![];
    if let (Some(l), Some(id)) = (&cx.live, id) {
        let w = l.game.world.borrow();
        let own = w.get(id).map(|e| match &e.effect {
            Some(f) if sparks => w.shaders_in(&f.name),
            _ if sparks => vec![],
            _ => w.shaders_of(&e.model, e.paint.as_deref()),
        });
        for (s, given) in own.unwrap_or_default() {
            for v in s.values.iter().filter(set) {
                if !all.iter().any(|a| a.0.name == v.name) {
                    all.push((v.clone(), given.get(&v.name).cloned().unwrap_or_else(|| v.given())));
                }
            }
        }
    }
    if all.is_empty() {
        let none = if sparks { "none of its particles has a shader" } else { "none of its materials has a shader" };
        note(ui, if cx.live.is_none() { "after loading" } else { none });
        return None;
    }
    rows(ui, cx, items, v, &all)
}
pub fn rows(ui: &mut Ui, cx: &mut Cx, items: &[Item], v: &Value, all: &[(OwnValue, Given)]) -> Option<Change> {
    let mut now = v.as_object().cloned().unwrap_or_default();
    let mut changed = false;
    ui.vertical(|ui| {
        for (o, base) in all {
            let own = now.contains_key(&o.name);
            let ink = if own { theme::bright() } else { theme::faint() };
            let l = egui::Label::new(RichText::new(&o.name).size(11.0).color(ink)).sense(egui::Sense::click());
            let l = ui.add(l);
            let l = if o.note.is_empty() { l } else { l.on_hover_text(&o.note) };
            if own && l.on_hover_text("Click to go back to the default").clicked() {
                now.remove(&o.name);
                changed = true;
                continue;
            }
            let (shown, size) = apart(now.get(&o.name).cloned().unwrap_or_else(|| json!(base)));
            let f = Field {
                path: format!("={}", o.name),
                title: o.name.clone(),
                section: "",
                part: None,
                default: Value::Null,
                shown: Value::Null,
                help: "",
                hint: hint(o),
            };
            let new = ui.push_id(&o.name, |ui| value::ui(ui, cx, items, &f, &[shown])).inner;
            let new = match new.map(|c| if o.kind == OwnKind::Int { strict::whole(c, i32::MIN) } else { c }) {
                Some(Change::All(v)) => v,
                Some(Change::Each(v)) if !v.is_empty() => v[0].clone(),
                _ => continue,
            };
            now.insert(o.name.clone(), together(new, size));
            changed = true;
        }
    });
    changed.then_some(Change::All(Value::Object(now)))
}
fn apart(v: Value) -> (Value, Option<Value>) {
    match v.get("set") {
        Some(set) => (set.clone(), v.get("size").cloned()),
        None => (v, None),
    }
}
fn together(set: Value, size: Option<Value>) -> Value {
    match size {
        Some(size) if set.as_str().is_some_and(|s| !s.is_empty()) => json!({ "set": set, "size": size }),
        _ => set,
    }
}
fn hint(o: &OwnValue) -> Hint {
    match (o.kind, o.range()) {
        (OwnKind::Image, _) => Hint::Asset(AssetKind::Texture),
        (OwnKind::Float(3), _) if o.is_color() => Hint::Color,
        (OwnKind::Float(4), _) if o.is_color() => Hint::Tint,
        (_, Some([a, b])) => Hint::Range(a, b, ""),
        (OwnKind::Int, None) => Hint::Step(0.05, ""),
        _ => Hint::Step(0.01, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn another_texture_keeps_the_metres_it_covers() {
        let far = json!({ "set": "peaks", "size": 3000 });
        assert_eq!(apart(far), (json!("peaks"), Some(json!(3000))));
        assert_eq!(together(json!("hills"), Some(json!(3000))), json!({ "set": "hills", "size": 3000 }));
        assert_eq!(together(json!(""), Some(json!(3000))), json!(""));
        assert_eq!(together(json!(0.5), None), json!(0.5));
        assert_eq!(apart(json!([1, 0, 0])), (json!([1, 0, 0]), None));
    }
    #[test]
    fn a_colour_gets_the_field_of_a_colour() {
        let v = |name: &str, kind, note: &str| {
            hint(&OwnValue { name: name.into(), kind, default: [0.0; 4], note: note.into() })
        };
        assert_eq!(v("rim", OwnKind::Float(3), "Colour of the edge"), Hint::Color);
        assert_eq!(v("wind", OwnKind::Float(3), "Where it blows to"), Hint::Step(0.01, ""));
        assert_eq!(v("cracks", OwnKind::Image, ""), Hint::Asset(AssetKind::Texture));
        assert_eq!(v("melt", OwnKind::Float(1), "How far, 0 to 2"), Hint::Range(0.0, 2.0, ""));
    }
}
