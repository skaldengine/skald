//! `facts`, `language`, `tr` und die Beschreibungen aus `story`, die die Bausteine `skald/dialogue`, `quests` … lesen.
use super::{
    R,
    access::{attempt, with},
    error::{bad, err},
};
use crate::{texts::Arg, world::Event};
use mlua::{Function, Lua, LuaSerdeExt, MultiValue, Table, UserData, UserDataFields, UserDataMethods, Value};
use serde::Serialize;

pub(super) fn register(lua: &Lua) -> R<()> {
    let g = lua.globals();
    g.set("facts", FactsU(String::new()))?;
    g.set("language", LanguageU)?;
    g.set("tr", lua.create_function(tr)?)?;
    g.set("_line_key", lua.create_function(|_, (who, t): (String, String)| Ok(crate::texts::line_key(&who, &t)))?)?;
    g.set("_story", lua.create_function(story)?)?;
    g.set("_compile", lua.create_function(compile)?)
}
/// Alle Tatsachen, deren Name so beginnt
pub(super) struct FactsU(String);
impl FactsU {
    fn name(&self, k: &str) -> String {
        if self.0.is_empty() { k.into() } else { format!("{}.{k}", self.0) }
    }
}
impl UserData for FactsU {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__index", |lua, t, k: String| {
            let name = t.name(&k);
            let v = with(lua, |w| (w.story.facts.get(&w.store, &name).cloned(), w.story.facts.is_group(&name)))?;
            match v {
                (Some(v), _) => lua.to_value(&v),
                (_, true) => Ok(Value::UserData(lua.create_userdata(FactsU(name))?)),
                _ => bad(with(lua, |w| w.story.facts.unknown(&name))?),
            }
        });
        m.add_meta_method("__newindex", |lua, t, (k, v): (String, Value)| {
            let name = t.name(&k);
            let v: serde_json::Value = lua.from_value(v)?;
            let old = attempt(lua, |w| {
                let old = w.story.facts.set(&mut w.store, &name, v.clone()).map_err(err)?;
                w.store_dirty |= old.is_some();
                Ok(old)
            })?;
            let Some(old) = old else { return Ok(()) };
            let e = lua.create_table()?;
            e.set("name", name.as_str())?;
            e.set("old", lua.to_value(&old)?)?;
            e.set("value", lua.to_value(&with(lua, |w| w.story.facts.get(&w.store, &name).cloned())?)?)?;
            lua.globals().get::<Function>("emit")?.call(("fact", e))
        });
        // Alle mit ihrem Wert, für Anzeigen und zum Nachsehen
        m.add_meta_method("__call", |lua, _, ()| {
            with(lua, |w| {
                let all = w.story.facts.0.keys();
                let all: serde_json::Map<_, _> =
                    all.map(|k| (k.clone(), w.story.facts.get(&w.store, k).cloned().unwrap_or_default())).collect();
                lua.to_value(&all)
            })?
        });
        // 1 = Tatsache, 2 = Gruppe, sonst nil
        m.add_method("has", |lua, t, k: String| {
            let name = t.name(&k);
            with(lua, |w| match (w.story.facts.0.contains_key(&name), w.story.facts.is_group(&name)) {
                (true, _) => Some(1),
                (_, true) => Some(2),
                _ => None,
            })
        });
    }
}
pub(super) struct LanguageU;
impl UserData for LanguageU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("now", |lua, _| with(lua, |w| w.texts.language()));
        f.add_field_method_get("source", |lua, _| with(lua, |w| w.texts.source.clone()));
        f.add_field_method_get("all", |lua, _| with(lua, |w| w.texts.languages.clone()));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("set", |lua, _, code: String| {
            attempt(lua, |w| {
                w.speak(Some(&code)).map_err(err)?;
                // Eine Sprache des Spiels gehört zu den Einstellungen, eine zum Testen nur zu diesem Spielstand
                if w.desk.settings.set("game.language", code[..].into()).is_ok() {
                    w.store.remove("_lang");
                } else {
                    w.store.insert("_lang".into(), code.clone().into());
                }
                w.store_dirty = true;
                w.events.push(Event::Language { now: code });
                Ok(())
            })
        });
    }
}
/// `tr("menu.start")`, `tr("wolves", { n = 3 })`, `tr("quest.a.title", nil, "Ausgangstext")`
fn tr(lua: &Lua, (key, args, source): (String, Option<Value>, Option<String>)) -> R<String> {
    let texts = with(lua, |w| w.texts.clone())?;
    let of = |n: &str| {
        let v: Value = match &args {
            Some(Value::Table(t)) => t.get(n).ok()?,
            // Ein Aufruf statt einer Tabelle: Gespräche schlagen Namen erst nach, wenn der Text sie braucht
            Some(Value::Function(f)) => f.call(n).ok()?,
            _ => return None,
        };
        match v {
            Value::Integer(i) => Some(Arg::Number(i as f64)),
            Value::Number(n) => Some(Arg::Number(n)),
            Value::Nil => None,
            v => v.to_string().ok().map(Arg::Text),
        }
    };
    Ok(texts.get(&key, source.as_deref(), &of))
}
/// Was es nur einmal gibt: `_story("bag")`
fn whole<T: Serialize>(lua: &Lua, v: &T) -> R<Value> {
    let o = mlua::serde::SerializeOptions::new().serialize_none_to_null(false).set_array_metatable(false);
    lua.to_value_with(v, o)
}
/// `_story("quest", "holz")` die Beschreibung, `_story("quest")` alle Namen
fn story(lua: &Lua, (kind, id): (String, Option<String>)) -> R<Value> {
    let s = with(lua, |w| w.story.clone())?;
    fn pick<T: Serialize>(lua: &Lua, m: &std::collections::BTreeMap<String, T>, id: Option<&str>) -> R<Value> {
        match id {
            None => lua.to_value(&m.keys().collect::<Vec<_>>()),
            // `None` soll als nil ankommen, nicht als leeres Ding
            Some(id) => m.get(id).map_or(Ok(Value::Nil), |v| {
                lua.to_value_with(v, mlua::serde::SerializeOptions::new().serialize_none_to_null(false))
            }),
        }
    }
    let id = id.as_deref();
    match &kind[..] {
        "cast" => pick(lua, &s.cast, id),
        "talk" => pick(lua, &s.talks, id),
        "quest" => pick(lua, &s.quests, id),
        "item" => pick(lua, &s.items, id),
        "codex" => pick(lua, &s.codex, id),
        "skill" => pick(lua, &s.skills, id),
        "recipe" => pick(lua, &s.kits.recipes, id),
        "shop" => pick(lua, &s.kits.shops, id),
        "hint" => pick(lua, &s.kits.hints, id),
        "feat" => pick(lua, &s.kits.feats, id),
        "map" => pick(lua, &s.kits.maps, id),
        "bag" => whole(lua, &s.kits.bag),
        "levels" => whole(lua, &s.kits.levels),
        _ => bad(format!("_story: unknown kind '{kind}'")),
    }
}
/// Text zu einer Funktion machen. Ein Ausdruck gibt seinen Wert zurück
fn compile(lua: &Lua, (code, name, env): (String, String, Table)) -> R<MultiValue> {
    let load = |c: &str| lua.load(c).set_name(format!("={name}")).set_environment(env.clone()).into_function();
    let f = load(&format!("return {code}")).or_else(|_| load(&code));
    match f {
        Ok(f) => Ok(MultiValue::from_vec(vec![Value::Function(f)])),
        Err(e) => bad(format!("{name}: '{code}' is not valid: {e}")),
    }
}
