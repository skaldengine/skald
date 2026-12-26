use crate::{action, panel::PANELS};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Same(&'static str),
    Shows,
    Hand(&'static str),
}

pub const SAME: &[(&str, &str)] = &[
    ("build", "project.build project.server"),
    ("check", "project.check"),
    ("component add", "make.vehicle"),
    ("cutscene key", "sequence.key sequence.new"),
    ("data add", "clips.new make.cave make.cloth make.compute make.decal make.indoor make.joint make.kerb make.light"),
    ("data add", "make.mist make.picture make.pool make.rail make.region make.river make.rope make.runoff"),
    ("data add", "make.scatter make.screen make.trigger make.wind moves.state tileset.tile"),
    ("data new", "bots.new clips.file data.new moves.new player.action player.option script.new shader.new"),
    ("data new", "sound.bus sprites.new story.fact story.quest story.talk tileset.new"),
    ("data set", "tool.tiles"),
    ("data unset", "sequence.delete"),
    ("debug", "debug.clear debug.errors debug.into debug.mark debug.out debug.over debug.pause"),
    ("docs", "manual.about"),
    ("edit redo", "edit.redo"),
    ("edit undo", "edit.undo"),
    ("editor discard", "play.discard"),
    ("editor keep", "play.keep"),
    ("editor pause", "play.pause"),
    ("editor play", "play.camera play.start"),
    ("editor step", "play.step"),
    ("editor stop", "play.stop"),
    ("effect new", "effect.new"),
    ("file copy", "effect.copy material.copy scene.copy"),
    ("file delete", "files.delete scene.delete"),
    ("file folder", "files.folder"),
    ("file move", "files.move files.rename scene.rename"),
    ("file uses", "find.name"),
    ("import", "file.import"),
    ("land add", "make.cliff make.lake make.path make.peak make.plateau make.road make.stream make.valley tool.land"),
    ("material new", "material.new"),
    ("model new", "model.new"),
    ("moves rename", "moves.rename"),
    ("new", "project.new"),
    ("object add", "make.area make.child make.empty make.fire make.point make.spot make.thing tool.block tool.brush"),
    ("object align", "arrange.back arrange.bottom arrange.front arrange.left arrange.right arrange.top"),
    ("object align", "arrange.x arrange.z"),
    ("object copy", "edit.copy edit.paste edit.paste_child edit.twice"),
    ("object delete", "edit.delete"),
    ("object get", "tool.measure"),
    ("object ground", "edit.ground"),
    ("object group", "edit.group"),
    ("object list", "arrange.same"),
    ("object move", "edit.cut"),
    ("object rename", "edit.rename"),
    ("object set", "edit.like_view edit.to_grid edit.to_view tool.all tool.move tool.rect tool.rotate tool.scale"),
    ("object shape", "make.capsule make.cube make.cylinder make.plane make.ramp make.sphere"),
    ("object spread", "arrange.spread_x arrange.spread_y arrange.spread_z arrange.stack"),
    ("object vary", "arrange.size arrange.turn"),
    ("perf", "profile.compare profile.mark profile.next profile.save"),
    ("prefab make", "edit.prefab"),
    ("prefab unpack", "edit.unpack"),
    ("prefab variant", "edit.variant"),
    ("replay", "play.again"),
    ("rewind", "play.back play.rewind"),
    ("save", "play.forget_saves"),
    ("scene new", "file.scene"),
    ("screen new", "screens.new"),
    ("sound new", "sound.new"),
    ("test", "bots.all"),
];

const SHOWS: &[&str] = &[
    "clips.back clips.compare clips.gear clips.handles clips.next clips.outlines clips.play clips.ways",
    "edit.all edit.hide edit.isolate edit.lock edit.none edit.show effect.try file.rebuild find.text palette",
    "play.next_player prefab.leave prefab.open profile.hold profile.open profile.target project.settings",
    "review.compare scene.next scene.script sequence.game sequence.play sequence.through",
    "tool.coarser tool.finer tool.hand tool.pivot tool.select tool.sides tool.snap tool.space tour.start",
    "view.focus view.follow view.front view.go1 view.go2 view.go3 view.go4 view.go5 view.go6 view.go7 view.go8",
    "view.go9 view.grid view.icons view.keep1 view.keep2 view.keep3 view.keep4 view.keep5 view.keep6 view.keep7",
    "view.keep8 view.keep9 view.light view.perspective view.realtime view.right view.solid view.top",
    "window.animation window.bigger window.console window.files window.full window.game window.hierarchy",
    "window.inspector window.profiler window.reset window.scene window.settings window.side_by_side window.small",
    "window.smaller window.versions",
];

const HAND: &[(&str, &str)] = &[
    (
        "review.after review.ask review.back review.keep review.off review.pause",
        "only the human decides how changes of agents are treated",
    ),
    ("play.keep_always play.shortcuts play.tick_none", "this is how the human wants to work, not part of the game"),
    (
        "file.quit project.close project.open scene.close",
        "this would take the project away from the human. Another game is reached with --game, over MCP with 'open'",
    ),
    ("file.save", "commands write the files at once, and what the human typed is theirs to save"),
    ("project.folder", "this opens a window of the operating system"),
    ("shader.nodes", "nodes are drawn by hand. The text of a shader comes from: skald data new shader NAME"),
];

const WINDOWS: &[(&str, &str)] = &[
    ("assets", "assets search"),
    ("bots", "test"),
    ("build", "build"),
    ("changes", "editor changes"),
    ("clips", "data get"),
    ("console", "state"),
    ("effects", "data get"),
    ("environment", "data set"),
    ("find", "file uses"),
    ("game", "look"),
    ("history", "edit list"),
    ("inspector", "object get"),
    ("library", "file list"),
    ("manual", "docs"),
    ("material", "data get"),
    ("moves", "data get"),
    ("outline", "object list"),
    ("packages", "package list"),
    ("player", "data get"),
    ("profile", "perf"),
    ("project", "data set"),
    ("review", "edit proposal"),
    ("screens", "object list"),
    ("scripts", "debug"),
    ("sequence", "cutscene key"),
    ("settings", ""),
    ("shaders", "data get"),
    ("sound", "data get"),
    ("sprites", "data get"),
    ("start", "new"),
    ("story", "story"),
    ("tileset", "data get"),
    ("versions", "git history"),
    ("viewport", "look"),
];

fn has(ids: &str, id: &str) -> bool {
    ids.split(' ').any(|i| i == id)
}
pub fn way(id: &str) -> Option<Way> {
    let same = SAME.iter().find(|s| has(s.1, id)).map(|s| Way::Same(s.0));
    let shows = || SHOWS.iter().any(|all| has(all, id)).then_some(Way::Shows);
    let hand = || HAND.iter().find(|h| has(h.0, id)).map(|h| Way::Hand(h.1));
    same.or_else(shows).or_else(hand)
}
pub fn window(id: &str) -> Option<&'static str> {
    WINDOWS.iter().find(|w| w.0 == id).map(|w| w.1)
}
pub fn named() -> impl Iterator<Item = &'static str> {
    let same = SAME.iter().map(|s| s.1).chain(HAND.iter().map(|h| h.0));
    same.chain(SHOWS.iter().copied()).flat_map(|ids| ids.split(' '))
}
pub fn windows() -> impl Iterator<Item = (&'static str, &'static str)> {
    WINDOWS.iter().copied()
}
pub fn can_run(id: &str) -> Result<()> {
    ensure!(
        action::find(id).is_some(),
        "the editor has no '{id}'. List everything it can do with: skald editor commands"
    );
    match way(id) {
        Some(Way::Shows) => Ok(()),
        Some(Way::Same(command)) => bail!("'{id}' has a command of its own that needs no window: skald {command}"),
        Some(Way::Hand(why)) => bail!("'{id}' stays with the human: {why}"),
        None => bail!("'{id}' is not in the table of commands yet"),
    }
}
pub fn table(find: &str) -> Value {
    let find = find.trim().to_lowercase();
    let fits = |id: &str, title: &str| find.is_empty() || id.contains(&find) || title.to_lowercase().contains(&find);
    let one = |a: &&action::Action| {
        let mut row = json!({"id": a.id, "title": a.title.trim_end_matches(" …"), "menu": a.menu});
        match way(a.id) {
            Some(Way::Same(command)) => row["command"] = json!(format!("skald {command}")),
            Some(Way::Shows) => row["command"] = json!(format!("skald editor run {}", a.id)),
            Some(Way::Hand(why)) => row["only_by_hand"] = json!(why),
            None => {}
        }
        row
    };
    let window = |p: &&crate::panel::PanelInfo| {
        let mut row = json!({"id": p.id, "title": p.title});
        if let Some(command) = window(p.id).filter(|c| !c.is_empty()) {
            row["command"] = json!(format!("skald {command}"));
        }
        row
    };
    json!({
        "commands": action::all().iter().filter(|a| fits(a.id, a.title)).map(one).collect::<Vec<_>>(),
        "windows": PANELS.iter().filter(|p| fits(p.id, p.title)).map(window).collect::<Vec<_>>(),
    })
}
