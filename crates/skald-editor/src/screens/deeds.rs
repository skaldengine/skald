use crate::{buttons, editor::Cx, prompt::Prompt, toast::Tone};
use serde_json::Map;
use skald_edit::{
    Value,
    actions::{Answer, Args},
    json,
};
use skald_screen::{Is, Kind, key as known, names, sample};

pub fn act(cx: &mut Cx, name: &str, mut args: Value) -> Option<Answer> {
    args["in"] = json!(cx.ed.screens.file);
    match buttons::run(cx, name, &Args::from(args)) {
        Ok(answer) => Some(answer),
        Err(e) => {
            cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
            None
        }
    }
}
pub fn set(cx: &mut Cx, what: &str, key: &str, value: Option<Value>) {
    let new = value.as_ref().map(|v| unknown(cx, what, key, v)).unwrap_or_default();
    if !new.is_empty() {
        cx.ed.docs.p.begin(&format!("Set {key} of {what}"));
        act(cx, "object.set", json!({ "what": "/", "with": new }));
    }
    match value {
        Some(value) => act(cx, "object.set", json!({ "what": what, "key": key, "value": value })),
        None => act(cx, "object.unset", json!({ "what": what, "key": key })),
    };
    if !new.is_empty() {
        cx.ed.docs.p.commit();
    }
}
fn unknown(cx: &Cx, what: &str, key: &str, value: &Value) -> Map<String, Value> {
    let (Some(s), Some(text)) = (&cx.ed.screens.seen, value.as_str()) else { return Map::new() };
    let block = s.find(what);
    let kind = block.map(|b| s.blocks[b].kind);
    let is = kind.and_then(|kind| known(kind, key)).map_or(Is::Text, |k| k.is);
    let all = if matches!(is, Is::Each) { vec![text.to_string()] } else { names(text).unwrap_or_default() };
    let new = all.into_iter().filter(|n| s.preview.is_some() && !s.knows(block, n));
    let value = |n: &str| serde_json::to_value(sample(is, kind, n)).unwrap_or_default();
    new.map(|n| (format!("preview.{n}"), value(&n))).collect()
}
pub fn choose(cx: &mut Cx, answer: Option<Answer>) {
    let path = |a: Answer| a.more.get("path").or_else(|| a.more.get("paths")?.get(0))?.as_str().map(String::from);
    if let Some(path) = answer.and_then(path) {
        cx.ed.screens.pick = Some(path);
    }
}

pub fn picked(cx: &Cx) -> Option<Args> {
    let s = &cx.ed.screens;
    let block = s.picked().filter(|b| b.up.is_some())?;
    Some(json!({ "what": block.name, "in": s.file }).into())
}
pub fn beside(cx: &Cx, later: bool) -> Option<Args> {
    let mut args = picked(cx)?;
    let s = cx.ed.screens.seen.as_ref()?;
    let at = s.find(cx.ed.screens.pick.as_deref()?)?;
    let all: Vec<usize> = s.children(s.blocks[at].up).collect();
    let nr = all.iter().position(|i| *i == at)?;
    let next = if later { all.get(nr + 1) } else { nr.checked_sub(1).and_then(|n| all.get(n)) }?;
    let side = if later { "after" } else { "before" };
    args.0.insert(side.into(), json!(s.blocks[*next].name));
    Some(args)
}
pub fn add(cx: &mut Cx, kind: Kind) {
    let mut args = json!({ "with": { "kind": kind.name() } });
    let own = &cx.ed.screens;
    if let (Some(b), Some(s)) = (own.picked(), &own.seen) {
        let full =
            b.kind == Kind::Button && b.values.contains_key("text") && s.children(s.find(&b.name)).next().is_none();
        let inside = b.kind.holds() && b.kind != Kind::List && !full || b.up.is_none();
        args[if inside { "parent" } else { "after" }] = json!(b.name);
    }
    let answer = act(cx, "object.add", args);
    choose(cx, answer);
}
pub fn rename(cx: &mut Cx, name: &str) {
    let Some(what) = cx.ed.screens.pick.clone() else { return };
    let answer = act(cx, "object.rename", json!({ "what": what, "name": name }));
    warn(cx, answer.as_ref());
    choose(cx, answer);
}
pub fn ask_name(cx: &mut Cx) {
    let Some(name) = cx.ed.screens.picked().map(|b| b.last().to_string()) else { return };
    let hint = "Unique among its brothers. Scripts that name the block are not changed, a message lists them";
    cx.ed.prompt = Some(Prompt::new("Rename block", hint, &name, rename));
}
pub fn warn(cx: &mut Cx, answer: Option<&Answer>) {
    for text in answer.iter().flat_map(|a| &a.warnings) {
        cx.ed.toasts.add(Tone::Info, text.clone());
    }
}
pub fn ask_new(cx: &mut Cx, like: &'static str) {
    cx.ed.screens.like = like;
    let hint = "The name is the file in screens/, for example pause or shop/stall";
    let title = if like == "empty" { "New screen".into() } else { format!("New screen, begins as {like}") };
    cx.ed.prompt = Some(Prompt::new(&title, hint, if like == "empty" { "" } else { like }, create));
}
pub fn script(cx: &mut Cx) -> Option<String> {
    let args = json!({ "name": cx.ed.screens.file });
    match buttons::run(cx, "screen.script", &args.into()) {
        Ok(answer) => {
            cx.ed.toasts.add(Tone::Info, "The lines that open this screen can be pasted into a script".to_string());
            answer.more.get("script")?.as_str().map(String::from)
        }
        Err(e) => {
            cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
            None
        }
    }
}
fn create(cx: &mut Cx, name: &str) {
    let args = json!({ "name": name, "like": cx.ed.screens.like });
    match buttons::run(cx, "screen.new", &args.into()) {
        Ok(answer) => {
            let file = answer.more.get("file").and_then(Value::as_str).unwrap_or_default();
            cx.ed.open_screen(file);
        }
        Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
    }
}
