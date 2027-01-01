use super::{
    Command,
    args::{Args, Kind::*, may},
};
use crate::{dev::Dev, session::Session};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};
use skald_core::{
    input::Device,
    settings::{Desk, Opt, Source, Val},
};

pub const SETTINGS: Command = Command::new(
    "settings",
    "Show or change what the player can set in the menu. Without key: all options and their values. Keys: \
     graphics.preset, graphics.shadows, display.vsync, … or keys.<action> and pad.<action> with a list of keys. \
     Unlike set, a value stays: with a window it is saved, without one it lasts until quit.",
    &[
        may("key", Text, "Option like graphics.water, or a group like graphics to list only that"),
        may("value", Text, "New value"),
        may("reset", Bool, "Back to the default: the key, the group or everything"),
    ],
    run,
);

fn run(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let desk = s.e.game.world.borrow().desk.clone();
    let key = a.text("key").unwrap_or("");
    let c = &desk.settings.catalog;
    let group = key.is_empty() || c.groups.iter().any(|g| g.name == key);
    let device = key.split_once('.').and_then(|(d, action)| Some((Device::of(d)?, action)));
    ensure!(
        group || device.is_some() || c.get(key).is_some(),
        "There is no option '{key}'. Groups: {}, keys, pad, wheel. 'skald settings <group>' lists its options",
        c.groups.iter().map(|g| &g.name[..]).collect::<Vec<_>>().join(", ")
    );
    if a.yes("reset") {
        s.e.game.eval(&match device {
            Some((d, action)) => format!("settings:reset_keys({action:?}, {:?})", d.name()),
            None => format!("settings:reset({key:?})"),
        })?;
    } else if let Some(v) = a.get("value") {
        ensure!(!group, "'{key}' is a group, name one of its options");
        match device {
            Some((d, action)) => bind(s, d, action, &a.list("value"))?,
            None => {
                let v = v.as_str().map_or_else(|| serde_json::from_value(v.clone()), |t| Ok(Val::parse(t)))?;
                s.e.game.eval(&format!("settings:set({key:?}, {})", serde_json::to_string(&v)?))?;
                let desk = &mut s.e.game.world.borrow_mut().desk;
                desk.settings.insist(key, v).map_err(anyhow::Error::msg)?;
            }
        }
    }
    s.e.obey(false);
    s.keep_prefs(true);
    let desk = s.e.game.world.borrow().desk.clone();
    if let Some((d, action)) = device {
        let a = desk.settings.actions.get(action).with_context(|| format!("Unknown action '{action}'"))?;
        return Ok(json!({"key": key, "value": desk.settings.bound(a, d), "default": a.on(d)}));
    }
    match c.get(key) {
        Some(o) => Ok(describe(&desk, o)),
        None => Ok(list(&desk, key)),
    }
}
fn bind(s: &mut Session, d: Device, action: &str, keys: &[String]) -> Result<()> {
    let n = d.name();
    let mut code = format!("for _ = 1, 9 do settings:unbind({action:?}, {n:?}, 1) end");
    for (k, key) in keys.iter().filter(|k| !k.is_empty()).enumerate() {
        code += &format!(" settings:bind({action:?}, {n:?}, {}, {key:?})", k + 1);
    }
    s.e.game.eval(&code).map(drop)
}
fn list(d: &Desk, group: &str) -> Value {
    let (mut all, mut from) = (Map::new(), Map::new());
    let s = &d.settings;
    for o in s.catalog.list.iter().filter(|o| group.is_empty() || o.section() == group) {
        if s.blocked(o, &d.machine) != Some("hidden") {
            all.insert(o.key.clone(), json!(s.get(&o.key)));
            let source = s.source(&o.key);
            if source != Source::Engine {
                from.insert(o.key.clone(), source.name().into());
            }
        }
    }
    let binds: Map<_, _> = s.saved.binds.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
    let mut v = json!({
        "values": all, "from": from, "changed_keys": binds, "card": d.machine.card, "language": s.language(),
    });
    if !s.scene.name.is_empty() {
        v["scene"] = s.scene.name.as_str().into();
    }
    v
}
fn describe(d: &Desk, o: &Opt) -> Value {
    let s = &d.settings;
    let mut v = json!({
        "key": o.key, "label": o.label.get("en"), "help": o.help.get("en"), "kind": o.kind(),
        "value": s.get(&o.key), "from": s.source(&o.key).name(),
        "default": s.default_value(&o.key), "default_from": s.default_source(&o.key).name(),
    });
    if s.default_source(&o.key) == Source::Scene {
        v["scene"] = s.scene.name.as_str().into();
    }
    if let Some(r) = o.range {
        (v["range"], v["step"]) = (json!(r), json!(o.step));
    }
    if o.kind() == "choice" {
        let from_list = d.machine.list(&o.source, &s.catalog.languages).into_iter().map(|p| p.value).collect();
        v["allowed"] = json!(if o.source.is_empty() { o.values.clone() } else { from_list });
    }
    if let Some(why) = s.blocked(o, &d.machine) {
        v["blocked"] = json!(match why {
            "when" => format!("Only used when {}", needs(o)),
            _ => format!("This computer does not offer '{}'", o.needs),
        });
    }
    v
}
fn needs(o: &Opt) -> String {
    o.when.keys().map(|k| format!("{k} is set accordingly")).collect::<Vec<_>>().join(" and ")
}
