use super::{all, help::spoken};
use crate::{
    cli::tree,
    commands::COMMANDS,
    mcp::{self, lines},
};
use skald_editor::{
    action,
    actions::ways::{self, Way},
    panel::PANELS,
};
use std::collections::BTreeSet;

const IN_A_WINDOW: &[(&str, &str)] = &[
    ("assets", "assets add, assets list"),
    ("changes", "object keep"),
    ("effects", "effect list"),
    ("game", "pause, press, resume, step"),
    ("inspector", "component list, component new, component remove, object unset, prefab apply, prefab changes"),
    ("inspector", "prefab revert, query, set"),
    ("library", "model list"),
    ("material", "material list"),
    ("packages", "package add, package check, package fetch, package new, package own, package remove"),
    ("packages", "package search, package show, package update, package why"),
    ("scripts", "data write"),
    ("screens", "screen list, screen script"),
    ("sequence", "film"),
    ("sound", "sound list"),
    ("versions", "git back, git changes, git keep, git name, git start, git state"),
];

const NOT_IN_THE_EDITOR: &[(&str, &str)] = &[
    (
        "the human sees or feels it in the open editor, only words and pictures for an agent need a command",
        "ai, anim, change, describe, inspect, match, shot, sound, state, strip, variants",
    ),
    ("this is how an agent talks with the open editor", "edit begin, edit end, editor commands"),
    ("this is how an agent talks with the open editor", "editor open, editor run, editor select, editor show"),
    ("this is how an agent talks with the open editor", "editor state"),
    ("this drives the dev mode, which the editor replaces", "bot, dev, eval, place, quit, restart, settings"),
    ("the editor always shows the whole scene, this is for its text", "scene format, scene list, scene split"),
    (
        "this older form of a scene is changed in the inspector, the commands are kept for games that have it",
        "scene add, scene copy, scene delete, scene get, scene move, scene prefab, scene set, scene unpack",
    ),
    (
        "it answers with a table or a report that is read outside of the editor",
        "balance, break, calm, car compare, car list, car test, compare, doctor, land at, land describe, land flat",
    ),
    (
        "it answers with a table or a report that is read outside of the editor",
        "land map, land section, lips, listen, material sheet, motions, pack check, pack list, playtest, recipe, sim, \
         sim ask, sim balance, sim bench, sim rules, sim run, sim why, text check, track check, track show, upscale",
    ),
    (
        "it writes a file once from a sentence or from numbers, and the editor then shows that file",
        "land sketch, sim bake, sim plan, text export, text ids, text import, track beside, track heights, voice",
    ),
    ("it is for the terminal of a human", "blender, edit, example, merge-file, package clean, play, types, upgrade"),
    ("it is for the terminal of a human", "vscode"),
    ("the editor has no button for it yet", "prefab variant"),
    ("it is for other programs", "directory, host, mcp, net, net find, net relay, net sim, net stats, net token"),
];

const ONLY_OVER_MCP: &[(&str, &str)] = &[("project open", "on the command line it is --game")];

fn on_the_line() -> BTreeSet<String> {
    let table = all().map(|a| spoken(a.name).trim_start_matches("skald ").to_string());
    let live = COMMANDS.iter().map(|c| c.name.to_string());
    tree::leaves().into_iter().map(|l| l.name).chain(live).chain(table).collect()
}
fn in_mcp() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for tool in mcp::list() {
        let name = tool["name"].as_str().unwrap().replace("simulate", "sim");
        let all = |key: &str| {
            let all = tool["inputSchema"]["properties"][key]["enum"].as_array().cloned()?;
            Some(all.iter().map(|d| d.as_str().unwrap().to_string()).collect::<Vec<_>>())
        };
        match (lines::TOPICS.iter().any(|t| t.name == name), all("command"), all("do")) {
            (true, Some(all), _) => {
                out.extend(all.into_iter().map(|c| if c == "open" { format!("{name} {c}") } else { c }))
            }
            (_, _, Some(all)) => out.extend(all.iter().map(|d| format!("{name} {d}"))),
            _ => drop(out.insert(name)),
        }
    }
    out
}
fn words<'a>(all: &'a [(&str, &'a str)]) -> impl Iterator<Item = &'a str> {
    all.iter().flat_map(|w| w.1.split(", "))
}
fn missing<'a>(what: impl IntoIterator<Item = &'a str>, all: &BTreeSet<String>) -> Vec<&'a str> {
    what.into_iter().filter(|w| !all.contains(*w)).collect()
}

#[test]
fn everything_the_editor_does_has_a_command_or_a_reason() {
    let ids: BTreeSet<&str> = action::all().iter().map(|a| a.id).collect();
    let without: Vec<&&str> = ids.iter().filter(|id| ways::way(id).is_none()).collect();
    assert!(without.is_empty(), "write into skald-editor/src/actions/ways.rs which command does this: {without:?}");
    let mut named = BTreeSet::new();
    for id in ways::named() {
        assert!(ids.contains(id), "the editor has no '{id}' any more, take it out of ways.rs");
        assert!(named.insert(id), "'{id}' stands twice in ways.rs");
    }
    let panels: BTreeSet<&str> = PANELS.iter().map(|p| p.id).collect();
    let without: Vec<&&str> = panels.iter().filter(|id| ways::window(id).is_none()).collect();
    assert!(without.is_empty(), "write into WINDOWS of ways.rs which command answers for this window: {without:?}");
    for (id, _) in ways::windows() {
        assert!(panels.contains(id), "there is no window '{id}' any more, take it out of ways.rs");
    }
    let commands = action::all().iter().filter_map(|a| match ways::way(a.id) {
        Some(Way::Same(command)) => Some(command),
        _ => None,
    });
    let commands: Vec<&str> = commands.chain(ways::windows().map(|w| w.1).filter(|c| !c.is_empty())).collect();
    for (place, all) in [("on the command line", on_the_line()), ("over MCP", in_mcp())] {
        let gone = missing(commands.iter().copied(), &all);
        assert!(gone.is_empty(), "ways.rs names what does not exist {place}: {gone:?}");
    }
}
#[test]
fn the_command_line_and_mcp_do_the_same_or_say_why_not() {
    let (line, mcp) = (on_the_line(), in_mcp());
    let is_other = |name: &String| lines::reason(name).is_some();
    let without: Vec<&String> = line.iter().filter(|n| !mcp.contains(*n) && !is_other(n)).collect();
    assert!(without.is_empty(), "not over MCP. Put them into a topic of mcp/lines.rs or give a reason: {without:?}");
    let alone: Vec<&String> =
        mcp.iter().filter(|n| !line.contains(*n) && !ONLY_OVER_MCP.iter().any(|o| o.0 == **n)).collect();
    assert!(alone.is_empty(), "only over MCP: {alone:?}");
    let reasons = lines::OTHERS.iter().map(|o| o.0);
    assert_eq!(missing(reasons, &line), [""; 0], "a reason in mcp/lines.rs for what does not exist any more");
    let both: Vec<&str> = lines::OTHERS.iter().map(|o| o.0).filter(|n| mcp.contains(*n)).collect();
    assert!(both.is_empty(), "these have a reason and a place over MCP: {both:?}");
}
#[test]
fn every_command_has_a_place_in_the_editor_or_a_reason() {
    let line = on_the_line();
    let mut seen: BTreeSet<&str> = ways::windows().map(|w| w.1).collect();
    seen.extend(action::all().iter().filter_map(|a| match ways::way(a.id) {
        Some(Way::Same(command)) => Some(command),
        _ => None,
    }));
    for (panel, _) in IN_A_WINDOW {
        assert!(PANELS.iter().any(|p| p.id == *panel), "no window '{panel}'");
    }
    let listed: Vec<&str> = words(IN_A_WINDOW).chain(words(NOT_IN_THE_EDITOR)).collect();
    assert_eq!(missing(listed.iter().copied(), &line), [""; 0], "there are no such commands any more");
    seen.extend(listed);
    let without: Vec<&String> = line.iter().filter(|n| !seen.contains(n.as_str())).collect();
    assert!(without.is_empty(), "say in acts/gaps.rs where the editor does this, or why it does not: {without:?}");
}
#[test]
fn the_tools_leave_room_for_the_work() {
    let size = |v: &serde_json::Value| v.to_string().len();
    let all = mcp::list();
    let total: usize = all.iter().map(size).sum();
    let each: Vec<String> = all.iter().map(|t| format!("{} {}", t["name"].as_str().unwrap(), size(t))).collect();
    let new = ["project", "stock", "measure", "data", "editor"];
    let old: usize = all.iter().filter(|t| !new.contains(&t["name"].as_str().unwrap())).map(size).sum();
    let old = old + size(&mcp::old_editor());
    assert!(total < 1, "BEFORE {} tools {old} bytes, AFTER {} tools {total} bytes: {each:?}", all.len() - 4, all.len());
    assert!(total < MOST, "{total} bytes are read by every agent at every start, {MOST} are allowed: {each:?}");
}
const MOST: usize = 80_000;
