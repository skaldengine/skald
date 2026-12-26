use super::plugin;
use mlua::{Function, Lua, Table};
use skald_packages::Packages;

fn changed(file: &str, text: &str) -> String {
    let own = "local COMPONENTS = {\n    [\"scripts/components/driver.luau\"] = \"Driver\",\n";
    let code = plugin(&Packages::default()).replace("local COMPONENTS = {\n", own);
    let lua = Lua::new();
    let made: Table = lua.load(code).eval().unwrap();
    let context = lua.create_table().unwrap();
    context.set("filePath", file).unwrap();
    let change: Function = made.get("transformSource").unwrap();
    let edits: Vec<Table> = change.call((text, context)).unwrap();
    let place = |t: &Table, line: &str, column: &str| -> (usize, usize) {
        (t.get::<usize>(line).unwrap() - 1, t.get::<usize>(column).unwrap() - 1)
    };
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let mut edits: Vec<_> = edits
        .iter()
        .map(|t| (place(t, "startLine", "startColumn"), place(t, "endLine", "endColumn"), t.get::<String>("newText")))
        .collect();
    edits.sort_by_key(|e| std::cmp::Reverse(e.0));
    for ((line, from), (end, to), new) in edits {
        assert_eq!(line, end);
        lines[line].replace_range(from..to, &new.unwrap());
    }
    lines.join("\n")
}

#[test]
fn the_editor_learns_what_the_engine_knows() {
    let says = [
        ("local menu = require(\"skald/menu\")", "local menu = require(\"@skald/menu\")"),
        ("local lamp = require 'parts/lamp'", "local lamp = require '@game/parts/lamp'"),
        ("local night = require(\"@lanterns/night\")", "local night = require(\"@lanterns/night\")"),
        ("on(\"hit\", function(e)", "on(\"hit\", function(e: HitEvent)"),
        (
            "    local off = on('match:kill', function( e ) end)",
            "    local off = on('match:kill', function( e: MatchKillEvent ) end)",
        ),
        ("net.on(\"hit\", function(p)", "net.on(\"hit\", function(p)"),
        ("on(\"my own\", function(e)", "on(\"my own\", function(e)"),
        ("on(\"hit\", function(e: any)", "on(\"hit\", function(e: any)"),
        ("function Driver:tick(dt)", "function Driver:tick(dt)"),
    ];
    for (text, wanted) in says {
        assert_eq!(changed("C:\\game\\scripts\\start.luau", text), wanted);
    }
}
#[test]
fn a_component_knows_itself() {
    let says = [
        ("function Driver:tick(dt)", "function Driver.tick(self: Driver, dt: number)"),
        ("function Driver:start()", "function Driver.start(self: Driver)"),
        ("function Driver:touched(other, hit)", "function Driver.touched(self: Driver, other: Object?, hit: any)"),
        ("function Driver:touched(other: Object)", "function Driver.touched(self: Driver, other: Object)"),
        ("function Driver:honk(loud)", "function Driver.honk(self: Driver, loud)"),
        ("function Driver.tick(self: Driver, dt: number)", "function Driver.tick(self: Driver, dt: number)"),
        ("    self:listen(\"lap\", function(e)", "    self:listen(\"lap\", function(e: LapEvent)"),
    ];
    for (text, wanted) in says {
        assert_eq!(changed("/home/me/game/scripts/components/driver.luau", text), wanted);
    }
}
