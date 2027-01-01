use super::{
    R,
    access::{attempt, with},
    error::bad,
};
use crate::{
    input::{Device, wheel::Goal},
    settings::{Desk, Opt, Pick, Section, Val},
    world::Event,
};
use mlua::{IntoLua, Lua, LuaSerdeExt, Table, UserData, UserDataFields, UserDataMethods, Value};

macro_rules! set {
    ($t:ident, $($k:literal => $v:expr),+ $(,)?) => { $($t.set($k, $v)?;)+ };
}

pub(super) fn register(lua: &Lua) -> R<()> {
    lua.globals().set("settings", SettingsU)
}
pub(super) struct SettingsU;
impl UserData for SettingsU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("language", |lua, _| with(lua, |w| w.desk.settings.language().to_string()));
        f.add_field_method_get("fresh", |lua, _| with(lua, |w| w.desk.fresh()));
        f.add_field_method_set("fresh", |lua, _, on: bool| with(lua, |w| w.desk.settings.saved.welcomed = !on));
        f.add_field_method_get("pads", |lua, _| with(lua, |w| !w.desk.machine.browser));
        f.add_field_method_get("wheel", |lua, _| with(lua, |w| Some(w.desk.wheel.clone()).filter(|n| !n.is_empty())));
        f.add_field_method_get("pad", |lua, _| with(lua, |w| Some(w.desk.pad.clone()).filter(|n| !n.is_empty())));
        f.add_field_method_get("wheel_pulls", |lua, _| with(lua, |w| w.desk.pulls.map(|p| p.name())));
        f.add_field_method_get("playstation", |lua, _| with(lua, |w| w.desk.playstation()));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        values(m);
        lists(m);
        keys(m);
        m.add_method("calibrate", |lua, _, what: Option<String>| {
            let goal = |n: String| {
                let all = Goal::ALL.map(|g| g.0).join(", ");
                Goal::of(&n).map_or_else(|| bad(format!("settings:calibrate: '{n}' is unknown. Allowed: {all}")), Ok)
            };
            let goal = what.map(goal).transpose()?;
            with(lua, |w| (w.desk.learn, w.desk.learned, w.desk.missed) = (goal, None, false))
        });
        m.add_method("calibrated", |lua, _, ()| {
            with(lua, |w| {
                let done = w.desk.learned.take().is_some();
                (done, done && !w.desk.missed)
            })
        });
        m.add_method("measuring", |lua, _, ()| {
            let now = with(lua, |w| w.desk.learn.map(|g| (g.name(), w.desk.reading.clone())))?;
            let Some((what, r)) = now else { return Ok(None) };
            let t = lua.create_table()?;
            set!(t, "what" => what, "progress" => r.as_ref().map_or(Some(0.0), |r| r.progress));
            if let Some(r) = r {
                set!(t, "device" => r.id, "axis" => r.axis + 1, "from" => r.from, "value" => r.value);
            }
            Ok(Some(t))
        });
        m.add_method("sticks", |lua, _, ()| {
            let t = lua.create_table()?;
            for (name, v) in ["left", "right"].into_iter().zip(with(lua, |w| w.desk.sticks)?) {
                t.set(name, lua.create_table_from([("x", v.x), ("y", v.y)])?)?;
            }
            Ok(t)
        });
        m.add_method("detect", |lua, _, ()| with(lua, |w| w.desk.detect = true));
        m.add_method("stats", |lua, _, ()| {
            let (s, card, busy) = with(lua, |w| (w.desk.stats, w.desk.machine.card.clone(), w.desk.detect))?;
            let t = lua.create_table()?;
            set!(t, "gpu_ms" => s.gpu_ms, "fps" => s.fps, "card" => card, "measuring" => busy);
            set!(t, "memory" => s.memory[0], "memory_total" => s.memory[1]);
            set!(t, "render" => s.render.to_vec(), "output" => s.output.to_vec());
            Ok(t)
        });
    }
}
fn values<M: UserDataMethods<SettingsU>>(m: &mut M) {
    m.add_method("get", |lua, _, k: String| {
        let v = attempt(lua, |w| {
            let s = &w.desk.settings;
            if s.catalog.get(&k).is_none() {
                return bad(format!("There is no option '{k}'. Available: {}", known(&w.desk)));
            }
            Ok(s.get(&k))
        })?;
        lua_val(lua, v)
    });
    m.add_method("set", |lua, _, (k, v): (String, Value)| {
        let v: Val = lua.from_value(v)?;
        attempt(lua, |w| w.desk.settings.set(&k, v).or_else(bad))?;
        told(lua, k)
    });
    m.add_method("reset", |lua, _, what: Option<String>| {
        let what = what.unwrap_or_default();
        with(lua, |w| w.desk.settings.reset(&what))?;
        told(lua, what)
    });
    m.add_method("save_point", |lua, _, ()| {
        let s = with(lua, |w| w.desk.settings.saved.clone())?;
        serde_json::to_string(&s).map_err(mlua::Error::external)
    });
    m.add_method("restore", |lua, _, s: String| {
        let s = serde_json::from_str(&s).map_err(mlua::Error::external)?;
        with(lua, |w| w.desk.settings.saved = s)?;
        told(lua, String::new())
    });
}
fn told(lua: &Lua, key: String) -> R<()> {
    with(lua, |w| w.events.push(Event::Setting { key }))
}
fn known(d: &Desk) -> String {
    d.settings.catalog.list.iter().map(|o| &o.key[..]).collect::<Vec<_>>().join(", ")
}
fn lua_val(lua: &Lua, v: Val) -> R<Value> {
    match v {
        Val::Bool(b) => b.into_lua(lua),
        Val::Num(n) => n.into_lua(lua),
        Val::Text(t) => t.into_lua(lua),
    }
}
fn lists<M: UserDataMethods<SettingsU>>(m: &mut M) {
    m.add_method("groups", |lua, _, ()| {
        let l = with(lua, |w| {
            let (s, m) = (&w.desk.settings, &w.desk.machine);
            let shown = |g: &str| s.catalog.list.iter().any(|o| o.section() == g && s.blocked(o, m) != Some("hidden"));
            let one = |g: &Section| (g.name.clone(), g.label.get(s.language()).to_string(), !shown(&g.name));
            s.catalog.groups.iter().map(one).collect::<Vec<_>>()
        })?;
        l.into_iter()
            .map(|(name, label, empty)| {
                let t = lua.create_table()?;
                set!(t, "name" => name, "label" => label, "empty" => empty);
                Ok(t)
            })
            .collect::<R<Vec<_>>>()
    });
    m.add_method("list", |lua, _, group: Option<String>| {
        let d = with(lua, |w| w.desk.clone())?;
        let in_group = |o: &&Opt| group.as_deref().is_none_or(|g| o.section() == g);
        let shown = d.settings.catalog.list.iter().filter(in_group);
        shown
            .filter(|o| d.settings.blocked(o, &d.machine) != Some("hidden"))
            .map(|o| option(lua, &d, o))
            .collect::<R<Vec<_>>>()
    });
}
fn option(lua: &Lua, d: &Desk, o: &Opt) -> R<Table> {
    let (t, s) = (lua.create_table()?, &d.settings);
    let l = s.language();
    let v = s.get(&o.key);
    set!(t, "key" => &o.key[..], "group" => o.section(), "kind" => o.kind());
    set!(t, "label" => o.label.get(l), "help" => o.help.get(l), "unit" => &o.unit[..]);
    set!(t, "default" => lua_val(lua, s.default_value(&o.key))?, "value" => lua_val(lua, v.clone())?);
    set!(t, "chosen" => s.chosen(&o.key), "sign" => o.sign, "confirm" => o.apply == "confirm");
    set!(t, "from" => s.source(&o.key).name(), "default_from" => s.default_source(&o.key).name());
    set!(t, "gpu" => o.gpu, "memory" => o.memory);
    let ms = o.ms.iter().map(|(k, v)| (&k[..], *v)).collect::<Vec<_>>();
    t.set("ms", lua.create_table_from(ms)?)?;
    for (k, w) in [("zero", o.zero.get(l)), ("preview", &o.preview[..])] {
        if !w.is_empty() {
            t.set(k, w)?;
        }
    }
    if let Some(why) = s.blocked(o, &d.machine) {
        t.set("blocked", why)?;
    }
    if let Some([a, b]) = o.range {
        set!(t, "min" => a, "max" => b, "step" => o.step);
    }
    if o.kind() == "choice" {
        t.set("values", choices(d, o).iter().map(|p| pick(lua, p, l)).collect::<R<Vec<_>>>()?)?;
    }
    Ok(t)
}
fn choices(d: &Desk, o: &Opt) -> Vec<Pick> {
    if !o.source.is_empty() {
        return d.machine.list(&o.source, &d.settings.catalog.languages);
    }
    let shared = d.settings.catalog.get("graphics.preset").map(|p| &p.names);
    let off = Pick::both("off", "Off", "Aus").label;
    let name = |v: &String| match o.names.get(v).or_else(|| shared?.get(v)) {
        Some(w) => w.clone(),
        None if v == "off" => off.clone(),
        None => v[..].into(),
    };
    o.values.iter().map(|v| Pick::new(&v[..], name(v))).collect()
}
fn pick(lua: &Lua, p: &Pick, lang: &str) -> R<Table> {
    let t = lua.create_table()?;
    set!(t, "value" => &p.value[..], "label" => p.label.get(lang));
    if let Some(m) = &p.missing {
        t.set("missing", &m[..])?;
    }
    Ok(t)
}
fn device(n: &str) -> R<Device> {
    Device::of(n).map_or_else(|| bad(format!("Unknown device '{n}'. Allowed: keys, pad, wheel")), Ok)
}
fn keys<M: UserDataMethods<SettingsU>>(m: &mut M) {
    m.add_method("actions", |lua, _, ()| {
        let d = with(lua, |w| w.desk.clone())?;
        let (s, l) = (&d.settings, d.settings.language());
        let group = |n: &str| s.actions.groups.iter().find(|g| g.name == n).map_or("", |g| g.label.get(l));
        let buttons: Vec<_> = s.actions.buttons().iter().map(|a| a.name.clone()).collect();
        s.actions
            .list
            .iter()
            .filter(|a| !a.off)
            .map(|a| {
                let t = lua.create_table()?;
                set!(t, "name" => &a.name[..], "label" => a.label.get(l), "fixed" => a.fixed);
                set!(t, "group" => &a.group[..], "group_label" => group(&a.group), "hold" => a.hold);
                Device::ALL.iter().try_for_each(|v| t.set(v.name(), s.bound(a, *v).to_vec()))?;
                t.set("keys2", a.keys2.clone())?;
                t.set("touch", buttons.contains(&a.name).then(|| a.on_button(l)))?;
                Ok(t)
            })
            .collect::<R<Vec<_>>>()
    });
    m.add_method("bind", |lua, _, (a, d, slot, key): (String, String, usize, String)| {
        let d = device(&d)?;
        attempt(lua, |w| w.desk.settings.bind(&a, d, slot.max(1) - 1, &key).or_else(bad))
    });
    m.add_method("unbind", |lua, _, (a, d, slot): (String, String, usize)| {
        let d = device(&d)?;
        attempt(lua, |w| w.desk.settings.unbind(&a, d, slot.max(1) - 1).or_else(bad))
    });
    m.add_method("reset_keys", |lua, _, (a, d): (String, String)| {
        let d = device(&d)?;
        with(lua, |w| w.desk.settings.reset_binds(&a, d))
    });
    m.add_method("clashes", |lua, _, (a, d, key): (String, String, String)| {
        let d = device(&d)?;
        let l = with(lua, |w| w.desk.settings.clashes(&a, d, &key))?;
        l.into_iter()
            .map(|c| {
                let t = lua.create_table()?;
                set!(t, "action" => c.action, "slot" => c.slot + 1);
                Ok(t)
            })
            .collect::<R<Vec<_>>>()
    });
    m.add_method("key_name", |lua, _, (key, d): (String, Option<String>)| {
        let d = device(d.as_deref().unwrap_or("keys"))?;
        with(lua, |w| w.desk.machine.key_name(d, &key, w.desk.playstation(), w.desk.settings.language()))
    });
    m.add_method("listen", |lua, _, d: Option<String>| {
        let d = d.as_deref().map(device).transpose()?;
        with(lua, |w| (w.desk.listen, w.desk.heard) = (d, None))
    });
    m.add_method("heard", |lua, _, ()| with(lua, |w| w.desk.heard.take()));
    m.add_method("_hear", |lua, _, key: String| with(lua, |w| (w.desk.listen, w.desk.heard) = (None, Some(key))));
}
