//! Ein Shader als Bild aus Knoten. Sie stehen in `shaders/<name>.nodes.toml`, und jede Änderung schreibt den Text daneben
//! neu, im selben Schritt für Rückgängig. Für die Engine gibt es nur den Text.
mod fields;
mod kinds;
#[cfg(test)]
mod tests;
mod view;
mod write;

pub use view::Picture;

use super::role::Table;
use crate::{editor::Cx, toast::Tone};
use anyhow::{Result, anyhow};
use egui::Context;
use kinds::Kind;
use serde_json::{Map, json};
use skald_edit::{Project, Value};

pub const START: &str = include_str!("start.toml");

pub fn file(name: &str) -> String {
    format!("shaders/{name}.nodes.toml")
}
/// Besteht dieser Shader aus Knoten?
pub fn has(cx: &mut Cx, name: &str) -> bool {
    let (f, p) = (file(name), &mut cx.ed.docs.p);
    p.has(&f) && p.open(&f).is_ok()
}
/// Text zu den Knoten, wie er sein müsste
fn drawn(p: &Project, name: &str) -> Result<String, String> {
    write::write(&write::read(p, &file(name))?, name)
}
/// `f` ändert Knoten, danach folgt der Text. Was sich nicht zeichnen lässt, nimmt niemand an. War schon vorher etwas
/// falsch, darf jede Änderung bleiben, sonst ließe es sich nie beheben
fn follow(p: &mut Project, name: &str, f: impl FnOnce(&mut Project) -> Result<()>) -> Result<()> {
    let sane = drawn(p, name).is_ok();
    f(p)?;
    match drawn(p, name) {
        Ok(t) => {
            let text = format!("shaders/{name}.slang");
            p.open_or_create(&text)?;
            p.set_text(&text, &t)
        }
        Err(e) if sane => Err(anyhow!(e)),
        Err(_) => Ok(()),
    }
}
/// Eine Änderung mit einem Klick
fn edit(cx: &mut Cx, name: &str, label: &str, f: impl FnOnce(&mut Project) -> Result<()>) -> bool {
    cx.ed.edit(label, |p| follow(p, name, f)).is_some()
}
/// Eine aus einem Feld: Solange jemand zieht, bleibt es ein Schritt
fn step(cx: &mut Cx, ctx: &Context, name: &str, label: &str, f: impl FnOnce(&mut Project) -> Result<()>) {
    cx.ed.step(ctx, label, |p| follow(p, name, f));
}
/// Beide Dateien eines neuen Shaders
pub fn create(p: &mut Project, name: &str) -> Result<()> {
    let f = file(name);
    p.create(&f)?;
    p.set_text(&f, &START.replace("\r\n", "\n"))?;
    follow(p, name, |_| Ok(()))
}
/// Ausprobierte Werte als Vorgaben in die Knoten schreiben
pub fn defaults(cx: &mut Cx, name: &str, values: &Table) {
    let f = file(name);
    edit(cx, name, &format!("New defaults in {f}"), |p| {
        for n in write::read(p, &f).map_err(|e| anyhow!(e))? {
            if let Some(v) = values.get(&n.name).filter(|v| v.is_number() || v.is_array()) {
                p.set(n.id, "value", v.clone())?;
            }
        }
        Ok(())
    });
}
/// Ab jetzt gehört der Text dem, der ihn schreibt
fn cut_loose(cx: &mut Cx, name: &str) {
    if cx.ed.edit(&format!("Keep only the text of {name}"), |p| p.remove_file(&file(name))).is_some() {
        cx.ed.toasts.add(Tone::Info, "The nodes are gone, the text is yours now. Undo brings them back");
    }
}
/// Neuer Knoten. Rückgabe: sein Name
fn add(cx: &mut Cx, name: &str, kind: &Kind) -> Option<String> {
    let f = file(name);
    let own = cx.ed.docs.p.free_name(&f, kind.id);
    let mut v = Map::from_iter([("name".to_string(), json!(own)), ("kind".to_string(), json!(kind.id))]);
    let more = match kind.id {
        "value" => json!({ "value": 0.5, "from": 0, "to": 1 }),
        "color" => json!({ "value": [0.8, 0.8, 0.8] }),
        "math" => json!({ "op": "multiply" }),
        _ => Value::Null,
    };
    v.extend(more.as_object().cloned().unwrap_or_default());
    let done = edit(cx, name, &format!("Add {}", kind.title.to_lowercase()), |p| {
        p.add_table(&f, "node", true, Value::Object(v)).map(drop)
    });
    done.then_some(own)
}
/// Ein Knoten geht, und mit ihm alle Linien zu ihm
fn remove(cx: &mut Cx, name: &str, node: &str) {
    edit(cx, name, &format!("Delete the node {node}"), |p| {
        for n in write::read(p, &file(name)).map_err(|e| anyhow!(e))? {
            if n.name == node {
                p.delete(&[n.id.into()])?;
                continue;
            }
            for i in n.kind.ins.iter().filter(|i| n.v.get(i.key).and_then(write::link).is_some_and(|l| l.0 == node)) {
                p.unset(n.id, i.key)?;
            }
        }
        Ok(())
    });
}
fn rename(cx: &mut Cx, name: &str, node: &str, to: &str) -> bool {
    let to = to.trim().replace([' ', '-'], "_");
    if !write::good(&to) {
        let t = "A node needs a name of letters from a to z, digits and _, and a letter first";
        cx.ed.toasts.add(Tone::Bad, t);
        return false;
    }
    edit(cx, name, &format!("Rename the node {node} to {to}"), |p| {
        for n in write::read(p, &file(name)).map_err(|e| anyhow!(e))? {
            if n.name == node {
                p.set(n.id, "name", json!(to))?;
            }
            for i in n.kind.ins {
                if let Some((_, out)) = n.v.get(i.key).and_then(write::link).filter(|l| l.0 == node) {
                    p.set(n.id, i.key, joined(&to, out))?;
                }
            }
        }
        Ok(())
    })
}
fn joined(node: &str, out: &str) -> Value {
    Value::String(if out.is_empty() { node.into() } else { format!("{node}.{out}") })
}
