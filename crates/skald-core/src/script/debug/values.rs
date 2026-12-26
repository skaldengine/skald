use super::{
    super::{R, access::amount, error::clean, roster},
    desk, eval,
    probe::Probe,
    stack::{self, At},
};
use anyhow::{Context, Result, bail};
use mlua::{AnyUserData, ObjectLike, Table, Value};
use serde::Serialize;
use std::cmp::Ordering;

const MOST: usize = 1000;
const FEW: usize = 6;
const LONG: usize = 200;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    pub name: String,
    pub text: String,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "is_flat")]
    pub inside: u32,
}
fn is_flat(n: &u32) -> bool {
    *n == 0
}
#[derive(Clone)]
pub(super) enum Kept {
    Locals(At),
    Captured(At),
    Globals(At),
    Of(Value, Named),
}
type Named = Vec<(String, Value)>;

fn keep(k: Kept) -> u32 {
    desk::with(|d| {
        let mut all = d.shelf.borrow_mut();
        all.push(k);
        all.len() as u32
    })
}
fn cut(s: &str, most: usize) -> String {
    match s.char_indices().nth(most) {
        Some((k, _)) => format!("{}…", &s[..k]),
        None => s.into(),
    }
}
fn number(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 { format!("{n:.0}") } else { n.to_string() }
}
pub(super) fn plain(p: &Probe, v: &Value) -> String {
    match v {
        Value::String(s) => s.to_string_lossy(),
        v => short(p, v),
    }
}
pub(super) fn short(p: &Probe, v: &Value) -> String {
    match v {
        Value::Nil => "nil".into(),
        Value::Boolean(b) => b.to_string(),
        Value::Integer(n) => n.to_string(),
        Value::Number(n) => number(*n),
        Value::Vector(v) => format!("({}, {}, {})", v.x(), v.y(), v.z()),
        Value::String(s) => format!("{:?}", cut(&s.to_string_lossy(), LONG)),
        Value::Table(t) => preview(p, t),
        Value::Function(f) => {
            let i = f.info();
            let name = i.name.unwrap_or_else(|| "function".into());
            match (i.short_src, i.line_defined) {
                (Some(file), Some(line)) if file != "[C]" => format!("{name} ({file}:{line})"),
                _ => name,
            }
        }
        Value::UserData(u) => named(u),
        v => v.type_name().into(),
    }
}
fn named(u: &AnyUserData) -> String {
    let kind = roster::kind_of(u);
    let text = u.to_string().unwrap_or_default();
    match kind {
        Some(k) if text.is_empty() || text.contains("0x") => k.name.into(),
        _ => cut(&text, LONG),
    }
}
fn preview(p: &Probe, t: &Table) -> String {
    let Ok((some, n, _)) = p.entries(t, FEW) else { return "{…}".into() };
    let one = |(k, v): &(Value, Value)| {
        let v = match v {
            Value::Table(_) => "{…}".into(),
            Value::Function(_) => "function".into(),
            v => cut(&short(p, v), 40),
        };
        match k {
            Value::Integer(_) | Value::Number(_) => v,
            k => format!("{} = {v}", key(p, k)),
        }
    };
    let mut all: Vec<String> = some.iter().map(one).collect();
    if n > FEW {
        all.push(format!("… {n} in all"));
    }
    if all.is_empty() { "{}".into() } else { format!("{{ {} }}", all.join(", ")) }
}
fn key(p: &Probe, k: &Value) -> String {
    let word = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_');
    match k {
        Value::String(s) if word(&s.to_string_lossy()) => s.to_string_lossy(),
        k => format!("[{}]", short(p, k)),
    }
}
pub(super) fn item(p: &Probe, name: String, v: Value) -> Item {
    let text = short(p, &v);
    let kind = match &v {
        Value::UserData(u) => roster::kind_of(u).map_or("userdata", |k| k.name),
        Value::Integer(_) => "number",
        v => v.type_name(),
    };
    let opens = match &v {
        Value::Table(_) => text != "{}",
        Value::UserData(u) => roster::kind_of(u).is_some(),
        Value::Vector(_) => true,
        _ => false,
    };
    Item { name, text, kind, inside: if opens { keep(Kept::Of(v, vec![])) } else { 0 } }
}

pub fn scopes(frame: u32) -> Vec<Item> {
    let Some((_, at)) = stack::find(frame) else { return vec![] };
    let one = |(name, k): (&str, Kept)| Item { name: name.into(), text: String::new(), kind: "scope", inside: keep(k) };
    let all = [("Locals", Kept::Locals(at)), ("Captured", Kept::Captured(at)), ("Globals", Kept::Globals(at))];
    all.into_iter().map(one).collect()
}
pub fn open(inside: u32) -> Result<Vec<Item>> {
    let (h, _) = stack::find(0).context("the script is not stopped")?;
    let p = &h.probe;
    let all = desk::with(|d| d.quietly(|| children(p, inside)))?;
    Ok(all.into_iter().map(|(n, v)| item(p, n, v)).collect())
}
fn kept(inside: u32) -> Option<Kept> {
    desk::with(|d| d.shelf.borrow().get((inside as usize).checked_sub(1)?).cloned())
}
fn children(p: &Probe, inside: u32) -> Result<Named> {
    match kept(inside).context("this value belongs to an earlier stop")? {
        Kept::Locals(at) => stack::locals(p, at).map_err(clean),
        Kept::Captured(at) => stack::captured(p, at).map_err(clean),
        Kept::Globals(_) => {
            let g = p.lua.globals();
            let all = g.pairs::<Value, Value>().flatten();
            let named = all.filter_map(|(k, v)| Some((k.as_string()?.to_string_lossy(), v)));
            let mut own: Named = named.filter(|(k, _)| p.is_own(k)).collect();
            own.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(own)
        }
        Kept::Of(v, _) => {
            let mut keys = vec![];
            let list = parts(p, &v, &mut keys).map_err(clean)?;
            desk::with(|d| d.shelf.borrow_mut()[inside as usize - 1] = Kept::Of(v, keys));
            Ok(list)
        }
    }
}
fn parts(p: &Probe, v: &Value, keys: &mut Named) -> R<Named> {
    Ok(match v {
        Value::Vector(v) => {
            let axes = [("x", v.x()), ("y", v.y()), ("z", v.z())];
            axes.map(|(n, x)| (n.to_string(), Value::Number(x as f64))).to_vec()
        }
        Value::UserData(u) => {
            let names = roster::kind_of(u).map(|k| (k.listing)().fields).unwrap_or_default();
            let read = |n: String| {
                let v = u.get::<Value>(n.as_str()).ok().filter(|v| !v.is_nil())?;
                Some((n, v))
            };
            names.into_iter().filter_map(read).collect()
        }
        Value::Table(t) => {
            let (mut all, n, meta) = p.entries(t, MOST)?;
            let rank = |k: &Value| amount(k).map_or((1, 0.0, key(p, k)), |n| (0, n, String::new()));
            all.sort_by(|(a, _), (b, _)| rank(a).partial_cmp(&rank(b)).unwrap_or(Ordering::Equal));
            let mut list: Named = vec![];
            for (k, v) in all {
                let name = key(p, &k);
                keys.push((name.clone(), k));
                list.push((name, v));
            }
            if n > list.len() {
                list.push((format!("… {} more", n - list.len()), Value::Nil));
            }
            if !meta.is_nil() {
                list.push(("(metatable)".into(), meta));
            }
            list
        }
        _ => vec![],
    })
}

pub fn change(inside: u32, name: &str, text: &str) -> Result<Item> {
    let (h, mine) = stack::find(0).context("the script is not stopped")?;
    let p = &h.probe;
    let k = kept(inside).context("this value belongs to an earlier stop")?;
    let at = match &k {
        Kept::Locals(at) | Kept::Captured(at) | Kept::Globals(at) => *at,
        Kept::Of(..) => mine,
    };
    let v = eval::run(p, at, text)?.into_iter().next().unwrap_or(Value::Nil);
    match &k {
        Kept::Locals(_) | Kept::Captured(_) => {
            if !stack::put(p, at, name, &v).map_err(clean)? {
                bail!("'{name}' cannot be changed here");
            }
        }
        Kept::Globals(_) => p.lua.globals().set(name, &v).map_err(clean)?,
        Kept::Of(Value::UserData(u), _) => {
            desk::with(|d| d.quietly(|| u.set(name, &v))).map_err(clean)?;
        }
        Kept::Of(Value::Table(t), keys) => {
            let key = keys.iter().find(|k| k.0 == name).with_context(|| format!("there is no entry '{name}'"))?;
            desk::with(|d| d.quietly(|| t.set(&key.1, &v))).map_err(clean)?;
        }
        Kept::Of(..) => bail!("a part of this value cannot be changed alone, change the whole value"),
    }
    Ok(item(p, name.into(), v))
}
