use std::collections::{BTreeMap, BTreeSet};

pub(super) const GLOBALS: &str = include_str!("../../../lua/types/globals.txt");
pub(super) const SHAPES: &str = include_str!("../../../lua/types/shapes.txt");
pub(super) const EVENTS: &str = include_str!("../../../lua/types/events.txt");
macro_rules! members {
    ($($topic:literal)*) => { &[$(include_str!(concat!("../../../lua/types/members/", $topic, ".txt"))),*] }
}
pub(super) const MEMBERS: &[&str] = members! {
    "objects" "characters" "bodies" "flat" "world" "view" "sound" "ui" "nav" "net" "cars" "sim"
};

#[derive(Clone, Copy)]
pub(super) struct Said {
    pub kind: &'static str,
    pub help: &'static str,
}
fn parted(line: &'static str) -> Said {
    let (kind, help) = line.split_once(" -- ").unwrap_or((line, ""));
    Said { kind, help }
}

pub(super) type All = BTreeMap<(&'static str, &'static str), Said>;

pub(super) fn members() -> All {
    let one = |line: &'static str| {
        let (kind, rest) = line.split_once('.')?;
        let end = rest.find(['(', ':'])?;
        Some(((kind, &rest[..end]), parted(&rest[end..])))
    };
    MEMBERS.iter().flat_map(|topic| topic.lines()).filter_map(one).collect()
}
pub(super) fn events() -> Vec<(&'static str, Said)> {
    EVENTS.lines().filter_map(|line| line.split_once(" = ")).map(|(name, rest)| (name, parted(rest))).collect()
}
fn named(line: &'static str) -> Option<&'static str> {
    let rest = line.strip_prefix("declare ")?;
    let rest = rest.strip_prefix("function ").unwrap_or(rest);
    rest.split(['(', ':']).next()
}
pub(super) fn globals() -> BTreeSet<&'static str> {
    GLOBALS.lines().filter_map(named).collect()
}
pub(super) fn is_shape(name: &str) -> bool {
    SHAPES.lines().filter_map(|line| line.strip_prefix("export type ")).any(|rest| rest.split(' ').next() == Some(name))
}
pub(super) fn say(help: &str) -> String {
    let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
    if help.is_empty() { help } else { format!("--- {help}\n") }
}
pub(super) fn declared() -> String {
    let one = |line: &'static str| {
        let Said { kind, help } = parted(line);
        say(help) + kind + "\n"
    };
    GLOBALS.lines().map(one).collect()
}
