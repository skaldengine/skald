use super::help::spoken;
use crate::{cli, commands::COMMANDS, mcp};
use skald_edit::actions::ALL;
use std::collections::{BTreeMap, BTreeSet};

const SAME: &[(&str, &str)] = &[
    ("arrange.back", "object align"),
    ("arrange.bottom", "object align"),
    ("arrange.front", "object align"),
    ("arrange.left", "object align"),
    ("arrange.right", "object align"),
    ("arrange.size", "object vary"),
    ("arrange.spread_x", "object spread"),
    ("arrange.spread_y", "object spread"),
    ("arrange.spread_z", "object spread"),
    ("arrange.stack", "object spread"),
    ("arrange.top", "object align"),
    ("arrange.turn", "object vary"),
    ("arrange.x", "object align"),
    ("arrange.z", "object align"),
    ("bots.all", "test"),
    ("edit.delete", "object delete"),
    ("edit.ground", "object ground"),
    ("edit.group", "object group"),
    ("edit.isolate", "look"),
    ("edit.prefab", "prefab make"),
    ("edit.redo", "edit redo"),
    ("edit.rename", "object rename"),
    ("edit.twice", "object copy"),
    ("edit.undo", "edit undo"),
    ("edit.unpack", "prefab unpack"),
    ("effect.copy", "file copy"),
    ("effect.new", "effect new"),
    ("file.import", "import"),
    ("file.quit", "quit"),
    ("file.scene", "scene new"),
    ("files.delete", "file delete"),
    ("files.folder", "file folder"),
    ("files.move", "file move"),
    ("files.rename", "file move"),
    ("find.name", "file uses"),
    ("make.cliff", "land add"),
    ("make.lake", "land add"),
    ("make.path", "land add"),
    ("make.peak", "land add"),
    ("make.plateau", "land add"),
    ("make.road", "land add"),
    ("make.stream", "land add"),
    ("make.valley", "land add"),
    ("manual.about", "docs"),
    ("material.copy", "file copy"),
    ("material.new", "material new"),
    ("model.new", "model new"),
    ("moves.rename", "moves rename"),
    ("play.again", "replay"),
    ("play.pause", "pause"),
    ("play.rewind", "rewind"),
    ("play.step", "step"),
    ("project.build", "build"),
    ("project.check", "check"),
    ("project.new", "new"),
    ("scene.copy", "file copy"),
    ("scene.delete", "file delete"),
    ("scene.rename", "file move"),
    ("screens.new", "screen new"),
    ("sequence.key", "cutscene key"),
    ("sequence.new", "cutscene key"),
    ("sound.new", "sound new"),
];

fn on_the_line() -> BTreeSet<String> {
    let table = ALL.iter().map(|a| spoken(a.name).trim_start_matches("skald ").to_string());
    let stock = ["sound list", "sound new"].map(String::from);
    cli::names().into_iter().chain(COMMANDS.iter().map(|c| c.name.to_string())).chain(table).chain(stock).collect()
}
fn in_mcp() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for tool in mcp::list() {
        let name = tool["name"].as_str().unwrap().replace("simulate", "sim");
        match tool["inputSchema"]["properties"]["do"]["enum"].as_array() {
            Some(all) => out.extend(all.iter().map(|d| format!("{name} {}", d.as_str().unwrap()))),
            None => drop(out.insert(name)),
        }
    }
    out
}
#[test]
fn commands_that_miss_a_place_are_listed() {
    let editor: BTreeMap<&str, &str> = skald_editor::action::all().iter().map(|a| (a.id, a.title)).collect();
    let (line, mcp) = (on_the_line(), in_mcp());
    for (id, name) in SAME {
        assert!(editor.contains_key(id), "the editor has no '{id}' any more, correct SAME");
        assert!(line.contains(*name) || mcp.contains(*name), "there is no '{name}' any more, correct SAME");
    }
    for a in ALL {
        let name = a.name.replacen('.', " ", 1);
        assert!(line.contains(&name) && mcp.contains(&name), "{name}");
    }
    let in_editor: BTreeSet<&str> = SAME.iter().map(|s| s.1).collect();
    let matched: BTreeSet<&str> = SAME.iter().map(|s| s.0).collect();
    let has = |name: &str| [in_editor.contains(name), line.contains(name), mcp.contains(name)];
    let all: BTreeSet<&String> = line.union(&mcp).collect();
    let only = |places: [bool; 3]| {
        let some: Vec<String> = all.iter().filter(|n| has(n) == places).map(|n| format!("- `{n}`\n")).collect();
        format!("{}\n\n{}\n", some.len(), some.concat())
    };
    let alone: Vec<String> = editor
        .iter()
        .filter(|(id, _)| !matched.contains(*id))
        .map(|(id, title)| format!("- `{id}` {title}\n"))
        .collect();
    let text = format!(
        "# Commands that miss a place\n\nMade by the test `commands_that_miss_a_place_are_listed` in \
         crates/skald-cli/src/acts/gaps.rs. Panels and settings of the editor are not commands and do not count.\n\n\
         ## Only in the editor: {}\n\n{}\n## Only on the command line: {}## Only in MCP: {}\
         ## Command line and MCP, not in the editor: {}## Command line and editor, not in MCP: {}\
         ## Editor and MCP, not on the command line: {}## In all three: {}",
        alone.len(),
        alone.concat(),
        only([false, true, false]),
        only([false, false, true]),
        only([false, true, true]),
        only([true, true, false]),
        only([true, false, true]),
        only([true, true, true]),
    );
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("commands-gaps.md"), &text).unwrap();
}
