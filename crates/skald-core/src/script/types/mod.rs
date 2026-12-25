mod kinds;
mod live;
mod members;
#[cfg(test)]
mod tests;
mod words;

use super::object::{Found, gather};
use crate::scene::object::{Component, Field, Want};
use kinds::{KINDS, kinds};
use members::Members;
use skald_packages::Packages;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};
use words::optional;

const GLOBALS: &str = include_str!("../../../lua/types/globals.txt");
const MEMBERS: &str = include_str!("../../../lua/types/members.txt");
const HEAD: &str = "-- Every name a script can use, for the completion of an editor. Written by: skald types\n";

fn camel(name: &str) -> String {
    let words = name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty());
    words.map(|w| w[..1].to_uppercase() + &w[1..]).collect()
}
fn title(found: &Found, one: &Component) -> String {
    let own = camel(&one.name);
    let twice = found.all.iter().filter(|c| camel(&c.name) == own).count() > 1;
    let taken = !one.file.is_empty() && KINDS.iter().any(|k| k.1 == own);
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
fn help(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() { text } else { format!(" -- {text}") }
}
fn component(one: &Component, name: &str) -> String {
    let luau = !one.file.is_empty();
    let (open, close, end) = if luau {
        (format!("export type {name} = {{"), "}", ",")
    } else {
        (format!("declare extern type {name} with"), "end", "")
    };
    let mut out = format!("{open}{}\n    object: Object{end}\n    active: boolean{end}\n", help(&one.help));
    if luau {
        let listen = format!("(self: {name}, name: string, f: (event: any) -> ()) -> () -> ()");
        let _ = writeln!(out, "    listen: {listen},");
    }
    for f in &one.fields {
        let _ = writeln!(out, "    {}: {}{end}{}", f.name, value(f, luau), help(&f.help));
    }
    if luau {
        out += "    [string]: any,\n";
    }
    out + close + "\n\n"
}
fn said() -> BTreeMap<(&'static str, &'static str), &'static str> {
    let line = |line: &'static str| {
        let (kind, rest) = line.split_once('.')?;
        let end = rest.find(['(', ':'])?;
        Some(((kind, &rest[..end]), &rest[end..]))
    };
    MEMBERS.lines().filter_map(line).collect()
}
fn engine(name: &str, all: &Members, own: &[(String, String)]) -> String {
    let said = said();
    let mut out = format!("declare extern type {name} with\n");
    let is_call = |name: &String| all.calls.contains_key(name) && all.fields.get(name).is_none_or(|f| f.read.is_none());
    for (field, known) in all.fields.iter().filter(|f| !is_call(f.0)) {
        let line = match said.get(&(name, field.as_str())) {
            Some(rest) if known.write.is_none() => format!("read {field}{rest}"),
            Some(rest) => format!("{field}{rest}"),
            None => known.line(field),
        };
        let _ = writeln!(out, "    {line}");
    }
    for (call, known) in all.calls.iter().filter(|c| is_call(c.0)) {
        if name == "Object" && matches!(call.as_str(), "get" | "add") {
            out += &reached(call, own);
            continue;
        }
        let known = said.get(&(name, call.as_str())).copied().unwrap_or(known);
        let gap = if known.starts_with("()") { "" } else { ", " };
        let _ = writeln!(out, "    function {call}(self{gap}{}", &known[1..]);
    }
    if all.open {
        out += "    [string]: any\n";
    }
    out + "end\n\n"
}
fn reached(call: &str, own: &[(String, String)]) -> String {
    let (more, may) = if call == "add" { (", values: any?", "") } else { ("", "?") };
    let one =
        |(word, kind): &(String, String)| format!("    function {call}(self, name: \"{word}\"{more}): {kind}{may}\n");
    own.iter().map(one).collect::<String>() + &format!("    function {call}(self, name: string{more}): any\n")
}
fn told() -> BTreeSet<&'static str> {
    let name = |line: &'static str| {
        let rest = line.strip_prefix("declare ")?;
        let rest = rest.strip_prefix("function ").unwrap_or(rest);
        rest.split(['(', ':']).next()
    };
    GLOBALS.lines().filter_map(name).collect()
}

pub fn types(packs: &Packages) -> anyhow::Result<String> {
    let found = gather(packs);
    let own: Vec<(String, String)> = found.all.iter().map(|c| (found.all.word(c), title(&found, c))).collect();
    let mut out = format!("{HEAD}\n");
    for (name, all) in kinds() {
        out += &engine(name, &all, &own);
    }
    for (one, (_, name)) in found.all.iter().zip(&own).filter(|(_, own)| own.1 != "Vehicle") {
        out += &component(one, name);
    }
    out += GLOBALS;
    let told = told();
    for name in live::names(packs).map_err(super::error::clean)?.iter().filter(|n| !told.contains(n.as_str())) {
        let _ = writeln!(out, "declare {name}: any");
    }
    Ok(out)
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
