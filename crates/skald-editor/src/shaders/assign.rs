//! Einen Shader benutzen: an den ausgewählten Dingen, als Material, über dem Bild, am Wasser, an Teilchen. Jeder Weg ist ein
//! Schritt für Rückgängig, und die ausprobierten Werte gehen mit.
use super::{
    role::{Table, helpers, said, table, with},
    users,
};
use crate::{asset::AssetKind, beside, editor::Cx, material, theme::icons, toast::Tone};
use egui::{Button, Ui};
use skald_edit::{Item, Project, ThingId, Value, json};
use skald_render::{Does, OwnShader};
use std::collections::BTreeMap;

pub struct It<'a> {
    pub shader: &'a OwnShader,
    pub text: &'a str,
    pub values: &'a Table,
}
/// Zeile eines Menüs. Rückgabe: angeklickt, das Menü geht dann zu
fn line(ui: &mut Ui, on: bool, icon: &str, title: &str, tip: &str) -> bool {
    let r = ui.add_enabled(on, Button::new(format!("{icon}   {title}"))).on_hover_text(tip).on_disabled_hover_text(tip);
    if r.clicked() {
        ui.close();
    }
    r.clicked()
}
pub fn menu(ui: &mut Ui, cx: &mut Cx, it: &It) {
    ui.set_min_width(250.0);
    let (d, some) = (it.shader.does, !cx.ed.select.is_empty());
    if d.things() {
        let tip = "Select things in the scene. They keep their textures, and only they get the shader";
        if line(ui, some, icons::SELECTION, "On the selected things", tip) {
            on_things(cx, it);
        }
    }
    if d.things() || d.decal {
        if line(ui, true, icons::PLUS, "As a new material", "In materials.toml, for anything you like") {
            new_material(cx, it);
        }
        let open = cx.ed.material.name.clone();
        let title = if open.is_empty() { "On the open material".into() } else { format!("On the material {open}") };
        if line(ui, !open.is_empty(), icons::PALETTE, &title, "The one in the Material panel") {
            on_material(cx, it, &open);
        }
    }
    if d.water {
        let is = |i: &Item| cx.ed.docs.p.sort(i.thing).is_some_and(|s| s.key == "water");
        let all: Vec<ThingId> = cx.ed.select.items().iter().filter(|i| is(i)).map(|i| i.thing).collect();
        if line(ui, !all.is_empty(), icons::WAVES, "On the selected water", "Select a [[water]] of the scene") {
            give(cx, it, &all);
        }
    }
    for (on, icon, title, key) in [
        (d.screen, icons::FRAME_CORNERS, "Over the picture of this scene", "screen"),
        (d.draw, icons::IMAGE, "Into a picture of this scene", "draw"),
        (d.light, icons::SUN, "As the light of this scene", "light"),
        (d.cell, icons::GRID_FOUR, "Let it compute in this scene", "compute"),
    ] {
        if on && line(ui, cx.ed.docs.inside.is_none(), icon, title, "A step of the scene. A prefab cannot contain one")
        {
            step(cx, it, key);
        }
    }
    if d.particle && !d.cell {
        particles(ui, cx, it);
    }
    if d.ribbon && line(ui, true, icons::COPY, "Copy the line for a script", "Trails are drawn by scripts") {
        cx.ed.copied = Some(trail(&it.shader.name, it.values));
        cx.ed.toasts.add(Tone::Good, "Copied. Paste it into a script");
    }
}
fn particles(ui: &mut Ui, cx: &mut Cx, it: &It) {
    let name = cx.ed.effects.name.clone();
    if !cx.ed.effects.held() {
        line(ui, false, icons::SPARKLE, "At particles", "Open an effect of the game in the Effects panel first");
        return;
    }
    let all = cx.ed.docs.p.list(&format!("effects/{name}.toml"));
    for i in all.iter().filter(|i| i.key == "emitter") {
        let one = if i.name.is_empty() { &i.label } else { &i.name };
        if line(ui, true, icons::SPARKLE, &format!("At {one} of the effect {name}"), "The open effect") {
            give(cx, it, &[i.id]);
        }
    }
}
/// Material von null, an dem schon alles steht, was der Shader braucht
fn fresh(cx: &Cx, it: &It) -> Table {
    let has = |s: &str| cx.ed.library.has(AssetKind::Texture, s);
    with(table(&it.shader.name, it.text, it.shader.does, has), &it.shader.name, it.values)
}
/// Ein altes bekommt den Shader, seine Werte, und was ihm dafür fehlt
fn onto(old: &Table, new: &Table, d: Does) -> Table {
    let mut out = old.clone();
    out.remove("values");
    for (k, v) in new {
        let own = ["shader", "values"].contains(&k.as_str());
        // Die Textur aus seinem Kopf ist für ein Material von null gedacht
        if own || !out.contains_key(k) && (k != "a" || !d.things()) {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}
fn plain(name: &str) -> String {
    name.replace(|c: char| !(c.is_ascii_alphanumeric() || c == '_'), "_").to_lowercase()
}
fn free(p: &mut Project, name: &str) -> String {
    let mut all = std::iter::once(name.to_string()).chain((2..).map(|n| format!("{name}_{n}")));
    all.find(|n| material::find(p, n).is_none()).unwrap_or_default()
}
fn add(p: &mut Project, name: &str, t: &Table) -> anyhow::Result<String> {
    let name = free(p, &plain(name));
    p.open_or_create("materials.toml")?;
    p.add_table("materials.toml", &name, false, Value::Object(t.clone()))?;
    Ok(name)
}
fn new_material(cx: &mut Cx, it: &It) {
    bring(cx, it, "");
    let t = fresh(cx, it);
    let name = &it.shader.name;
    if let Some(n) = cx.ed.edit(&format!("New material with {name}"), |p| add(p, name, &t)) {
        cx.ed.toasts.add(Tone::Good, format!("{n} is in materials.toml. Drag it onto a thing"));
        cx.ed.open_material(&n);
    }
}
fn on_material(cx: &mut Cx, it: &It, name: &str) {
    bring(cx, it, "");
    let new = fresh(cx, it);
    let old = users::look(cx, name);
    let all = onto(&old, &new, it.shader.does);
    cx.ed.edit(&format!("Give {name} the shader {}", it.shader.name), |p| {
        let Some(id) = material::find(p, name) else {
            anyhow::bail!("{name} is not in materials.toml of this game. Duplicate it first, then change the copy")
        };
        set(p, id, &all, &old)
    });
}
/// Nur was anders ist, der Rest behält seine Schreibweise
fn set(p: &mut Project, id: ThingId, new: &Table, old: &Table) -> anyhow::Result<()> {
    for (k, v) in new.iter().filter(|(k, v)| old.get(*k) != Some(*v)) {
        p.set(id, k, v.clone())?;
    }
    old.keys().filter(|k| !new.contains_key(*k)).try_for_each(|k| p.unset(id, k))
}
/// Jedes ihrer Materialien bekommt eine Fassung mit dem Shader. Andere Dinge mit demselben Material bleiben, wie sie sind
fn on_things(cx: &mut Cx, it: &It) {
    let items = cx.ed.select.items().to_vec();
    let all: Vec<_> = items.iter().filter_map(|i| Some((*i, users::worn(cx, *i)?.1))).collect();
    if all.is_empty() {
        return cx.ed.toasts.add(Tone::Bad, "Nothing you selected has a model. Select a thing you can see");
    }
    bring(cx, it, "");
    let new = fresh(cx, it);
    let shader = &it.shader.name;
    let olds: BTreeMap<String, Table> =
        all.iter().flat_map(|a| &a.1).map(|(_, m)| (m.clone(), users::look(cx, m))).collect();
    let first = cx.ed.edit(&format!("Put the shader {shader} on the selection"), |p| {
        let mut made: BTreeMap<&String, String> = BTreeMap::new();
        for (m, old) in &olds {
            let name = if old.get("shader").is_some_and(|s| s == shader.as_str()) {
                // Es hat ihn schon, dann geht es nur noch um die Werte
                if let Some(id) = material::find(p, m) {
                    set(p, id, &onto(old, &new, it.shader.does), old)?;
                }
                m.clone()
            } else {
                add(p, &format!("{m}_{shader}"), &onto(old, &new, it.shader.does))?
            };
            made.insert(m, name);
        }
        for (i, worn) in &all {
            for (slot, m) in worn.iter().filter(|w| made.get(&w.1).is_some_and(|n| *n != w.1)) {
                p.set(i.thing, &format!("paint.{slot}"), json!(made[m]))?;
            }
        }
        Ok(made.into_values().next())
    });
    if let Some(n) = first.flatten() {
        cx.ed.material = Default::default();
        cx.ed.material.name = n;
    }
}
/// Wasser und Quellen eines Effekts: nur Shader und Werte
fn give(cx: &mut Cx, it: &It, all: &[ThingId]) {
    let values = Value::Object(it.values.clone());
    cx.ed.edit(&format!("Give it the shader {}", it.shader.name), |p| {
        all.iter().try_for_each(|i| {
            p.set(*i, "shader", json!(it.shader.name))?;
            if it.values.is_empty() { p.unset(*i, "values") } else { p.set(*i, "values", values.clone()) }
        })
    });
}
/// So heißt ein Schritt
fn called(v: &Table) -> &str {
    v.get("name").or(v.get("shader")).and_then(|n| n.as_str()).unwrap_or_default()
}
/// Was sein Kopf außerdem zeigt: Schritte, deren Speicher oder Bild er liest. Was die Szene schon hat, bleibt
fn bring(cx: &mut Cx, it: &It, key: &str) {
    let list = cx.ed.docs.list();
    let has = |table: &str, t: &Table| {
        let same = |v: &Value| v.as_object().is_some_and(|v| called(v) == called(t));
        list.iter().any(|i| i.key == table && cx.ed.docs.p.values(i.id).is_some_and(same))
    };
    let new: Vec<_> = helpers(it.text, key).into_iter().filter(|(k, t)| !has(k, t)).collect();
    if new.is_empty() || cx.ed.docs.inside.is_some() {
        return;
    }
    let file = cx.ed.docs.main();
    cx.ed.edit(&format!("Steps that {} needs", it.shader.name), |p| {
        p.open(&file)?;
        let all = new.into_iter();
        all.map(|(k, t)| beside::add(p, std::slice::from_ref(&file), k, Value::Object(t)).map(drop))
            .collect::<anyhow::Result<()>>()
    });
}
/// `key`: `screen`, `draw`, `light` oder `compute`
fn step(cx: &mut Cx, it: &It, key: &str) {
    let name = &it.shader.name;
    let table = if key == "compute" { "compute" } else { "screen" };
    bring(cx, it, key);
    let mut t = with(said(name, it.text, if key == "light" { table } else { key }), name, it.values);
    match key {
        "draw" if !t.contains_key("picture") => drop(t.insert("picture".into(), json!({}))),
        // So finden ihn die anderen Shader
        "compute" if !t.contains_key("name") => drop(t.insert("name".into(), plain(name).into())),
        "light" => drop(t.insert("at".into(), "light".into())),
        "screen" if t.get("at").is_some_and(|a| a == "light") => drop(t.remove("at")),
        _ => {}
    }
    let own = called(&t).to_string();
    let list = cx.ed.docs.list();
    let same = |v: &Value| v.as_object().is_some_and(|v| called(v) == own);
    let there = list.iter().find(|i| i.key == table && cx.ed.docs.p.values(i.id).is_some_and(same));
    if let Some(i) = there {
        cx.ed.toasts.add(Tone::Info, format!("The scene already has {own}, it is selected now"));
        return cx.ed.select.set([i.id.into()]);
    }
    let file = cx.ed.docs.main();
    let done = cx.ed.edit(&format!("Use the shader {name} in the scene"), |p| {
        p.open(&file)?;
        beside::add(p, std::slice::from_ref(&file), table, Value::Object(t))
    });
    if let Some(i) = done {
        cx.ed.select.set([i]);
    }
}
fn trail(name: &str, values: &Table) -> String {
    let one = |v: &Value| match v {
        Value::Array(a) => format!("{{ {} }}", a.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ")),
        v => v.to_string(),
    };
    let all: Vec<String> = values.iter().map(|(k, v)| format!("{k} = {}", one(v))).collect();
    let more = if all.is_empty() { String::new() } else { format!(", values = {{ {} }}", all.join(", ")) };
    format!("fx:trail{{ who = hero, life = 0.4, shader = \"{name}\"{more} }}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_material_keeps_what_it_has() {
        let t = |v: Value| v.as_object().cloned().unwrap();
        let old = t(json!({ "a": { "set": "wood" }, "reach": 1, "shader": "x", "values": { "k": 1 } }));
        let new = t(json!({ "a": { "set": "ice" }, "reach": 0.3, "moss": 0.2, "shader": "y" }));
        let d = Does { surface: true, ..Default::default() };
        let want = t(json!({ "a": { "set": "wood" }, "reach": 1, "moss": 0.2, "shader": "y" }));
        assert_eq!(onto(&old, &new, d), want);
        assert!(!onto(&Table::new(), &new, d).contains_key("a"));
        assert_eq!(plain("bricks:mossy"), "bricks_mossy");
    }
    #[test]
    fn a_trail_is_a_line_of_luau() {
        let v = json!({ "far": 2, "tint": [1, 0.5, 0] });
        let want = "fx:trail{ who = hero, life = 0.4, shader = \"wave\", values = { far = 2, tint = { 1, 0.5, 0 } } }";
        assert_eq!(trail("wave", v.as_object().unwrap()), want);
        assert_eq!(trail("wave", &Table::new()), "fx:trail{ who = hero, life = 0.4, shader = \"wave\" }");
    }
}
