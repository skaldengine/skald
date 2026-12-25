#[cfg(test)]
mod agree;
mod engine;
mod kinds;
mod live;
mod members;
mod modules;
#[cfg(test)]
mod plugged;
#[cfg(test)]
mod tests;
mod told;
mod words;

use super::object::{Found, gather};
use crate::scene::object::{Component, Field, Want};
use engine::engine;
use kinds::{KINDS, kinds};
pub use modules::modules;
use skald_packages::Packages;
use std::fmt::Write;
use told::say;
use words::optional;

const PLUGIN: &str = include_str!("../../../lua/types/plugin.luau");
const HEAD: &str = "-- Every name a script can use, for the completion of an editor. Written by: skald types\n";

fn camel(name: &str) -> String {
    let words = name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty());
    words.map(|w| w[..1].to_uppercase() + &w[1..]).collect()
}
fn title(found: &Found, one: &Component) -> String {
    let own = camel(&one.name);
    let twice = found.all.iter().filter(|c| camel(&c.name) == own).count() > 1;
    let taken = !one.file.is_empty() && (KINDS.iter().any(|k| k.1 == own) || told::is_shape(&own));
    if twice || taken { camel(&one.from.to_string()) + &own } else { own }
}
fn kind(want: &Want, luau: bool) -> String {
    match want {
        Want::Any => "any".into(),
        Want::Number => "number".into(),
        Want::Text | Want::Asset(_) => "string".into(),
        Want::YesNo => "boolean".into(),
        Want::Vector => "vector".into(),
        Want::Color => "{ number }".into(),
        Want::List => "{ any }".into(),
        Want::Table => "{ [string]: any }".into(),
        Want::Object if luau => "Object".into(),
        Want::Objects if luau => "{ Object }".into(),
        Want::Object => "string".into(),
        Want::Objects => "{ string }".into(),
        Want::Function => "((...any) -> ...any)".into(),
        Want::Choice(words) => words.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(" | "),
        Want::Group(fields) => {
            let all = fields.iter().map(|f| format!("{}: {}", f.name, optional(kind(&f.want, luau))));
            format!("{{ {} }}", all.collect::<Vec<_>>().join(", "))
        }
    }
}
fn value(f: &Field, luau: bool) -> String {
    let kind = kind(&f.want, luau);
    if f.must || f.default.is_some() { kind } else { optional(kind) }
}
fn component(one: &Component, name: &str) -> String {
    let luau = !one.file.is_empty();
    let (open, close, end) = if luau {
        (format!("export type {name} = {{\n"), "}", ",")
    } else {
        (format!("declare extern type {name} with\n\n"), "end", "")
    };
    let mut out = say(&one.help) + &open;
    let mut put = |name: &str, kind: &str, help: &str| {
        for line in say(help).lines().chain([format!("{name}: {kind}{end}").as_str()]) {
            let _ = writeln!(out, "    {line}");
        }
    };
    put("object", "Object", "The object that carries this component");
    put("active", "boolean", "Is it switched on?");
    if luau {
        let listen = format!("(self: {name}, name: EventName, f: (event: any) -> ()) -> () -> ()");
        put("listen", &listen, "Calls f whenever this event happens, as long as the component is switched on");
    }
    for f in &one.fields {
        put(&f.name, &value(f, luau), &f.help);
    }
    if luau {
        out += "    [string]: any,\n";
    }
    out + close + "\n\n"
}
fn event(name: &str) -> String {
    camel(name) + "Event"
}
fn events() -> String {
    let all = told::events();
    let mut out = String::new();
    for (name, said) in &all {
        let _ = writeln!(out, "{}export type {} = {}", say(said.help), event(name), said.kind);
    }
    let names: String = all.iter().map(|e| format!("\"{}\" | ", e.0)).collect();
    out + &format!("export type EventName = {names}string\n\n")
}

pub fn types(packs: &Packages) -> anyhow::Result<String> {
    let (found, said) = (gather(packs), told::members());
    let own: Vec<(String, String)> = found.all.iter().map(|c| (found.all.word(c), title(&found, c))).collect();
    let mut out = format!("{HEAD}\n{}\n{}", told::SHAPES, events());
    for (name, all) in kinds() {
        out += &engine(name, &all, &said, &own);
    }
    for (one, (_, name)) in found.all.iter().zip(&own).filter(|(_, own)| own.1 != "Vehicle") {
        out += &component(one, name);
    }
    out += &told::declared();
    let told = told::globals();
    for name in live::names(packs).map_err(super::error::clean)?.iter().filter(|n| !told.contains(n.as_str())) {
        let _ = writeln!(out, "declare {name}: any");
    }
    Ok(out)
}
fn list(name: &str, all: impl Iterator<Item = (String, String)>) -> String {
    let all: String = all.map(|(word, kind)| format!("    [\"{word}\"] = \"{kind}\",\n")).collect();
    format!("local {name} = {{\n{all}}}\n")
}
pub fn plugin(packs: &Packages) -> String {
    let found = gather(packs);
    let events = told::events().into_iter().map(|e| (e.0.to_string(), event(e.0)));
    let own = found.all.iter().filter(|c| !c.file.is_empty()).map(|c| (c.file.clone(), title(&found, c)));
    list("EVENTS", events) + &list("COMPONENTS", own) + PLUGIN
}
pub fn template(name: &str) -> String {
    let kind = camel(name);
    format!(
        "-- What it does, in one sentence\n\
         local {kind} = component({{\n    speed = slider(1, 0, 10, \"m/s\"), -- what this value means\n}})\n\n\
         function {kind}.start(self: {kind})\nend\n\n\
         function {kind}.tick(self: {kind}, dt: number)\nend\n\n\
         return {kind}\n"
    )
}
