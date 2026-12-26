use super::{Action, Answer, Arg, Args, Effect, Kind};
use crate::{
    Project,
    project::{PIECES, View},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};

pub(super) const LAND_ADD: Action = Action {
    name: "land.add",
    help: "Add one river, lake, hill or road to a landscape that is there",
    args: &[
        Arg::must("kind", Kind::Choice(PIECES), "What it is"),
        Arg::must(
            "points",
            Kind::Texts,
            "Places as x,z: one for a lake, peak or plateau, two or more along a river, valley, cliff, road or path",
        ),
        Arg::may("with", Kind::Pairs, "More keys of its [[layer]] or [[spline]], such as width=8"),
        Arg::flag("name", Kind::Text, "Its name in the landscape, usually the kind"),
        Arg::flag("land", Kind::Text, "The file in lands/, default is that of the scene"),
        Arg::flag("scene", Kind::Text, "The scene whose landscape it is, default is the open one or the start scene"),
    ],
    effect: Effect::Changes,
    run: Some(add_to_land),
};
pub(super) const MOVES_RENAME: Action = Action {
    name: "moves.rename",
    help: "Rename a state of a movement graph and all ways that lead to it",
    args: &[
        Arg::must("state", Kind::Text, "The state as it is called now"),
        Arg::must("name", Kind::Text, "The new name"),
        Arg::flag("file", Kind::Text, "The file in moves/, only needed if several have this state"),
    ],
    effect: Effect::Changes,
    run: Some(rename_state),
};
pub(super) const CUTSCENE_KEY: Action = Action {
    name: "cutscene.key",
    help: "Write the view of the last 'skald look' into a cutscene, a new one begins with it",
    args: &[
        Arg::must("name", Kind::Text, "The file in cutscenes/, created if it is missing"),
        Arg::flag("at", Kind::Number, "Seconds since the cutscene began"),
        Arg::flag("new", Kind::YesNo, "Add another shot behind the last one that begins with this view"),
        Arg::flag("pos", Kind::Vector, "Where the camera stands, default is the view of the running game"),
        Arg::flag("look", Kind::Vector, "The point it looks at, default is that of the running game"),
        Arg::flag("fov", Kind::Number, "Degrees from the lower to the upper edge"),
    ],
    effect: Effect::Changes,
    run: Some(cutscene_key),
};

fn add_to_land(p: &mut Project, args: &Args) -> Result<Answer> {
    let points = match args.get("points") {
        Some(Value::Array(all)) => all.iter().filter_map(Value::as_str).map(place).collect::<Result<Vec<_>>>()?,
        one => vec![place(one.and_then(Value::as_str).unwrap_or_default())?],
    };
    let land = match args.text("land") {
        Some(name) => name.to_string(),
        None => land_of(p, args.text("scene").unwrap_or_default())?,
    };
    let files = p.land_files(&land)?;
    let with = args.get("with").and_then(Value::as_object).cloned().unwrap_or_default();
    let kind = args.text("kind").unwrap_or_default();
    let (_, name) = p.add_to_land(&files, kind, &points, args.text("name"), &with)?;
    Ok(Answer {
        more: Map::from_iter([("land".into(), json!(land)), ("name".into(), json!(name))]),
        ..Answer::default()
    })
}
fn place(text: &str) -> Result<[f64; 2]> {
    let all: Option<Vec<f64>> = text.split([',', ';']).map(|v| v.trim().parse().ok()).collect();
    let all = all.and_then(|v| <[f64; 2]>::try_from(v).ok()).filter(|v| v.iter().all(|v| v.is_finite()));
    all.with_context(|| format!("'{text}' has to be a place as x,z, for example -120,40"))
}
fn land_of(p: &Project, scene: &str) -> Result<String> {
    let root = p.root(&format!("scenes/{scene}.toml"));
    let land = root.and_then(|r| p.get(r, "land")).and_then(|l| l.as_str().map(String::from));
    land.filter(|l| !l.is_empty()).with_context(|| {
        format!("the scene '{scene}' has no landscape. Name one with --land, or write land = \"name\" into the scene")
    })
}
fn rename_state(p: &mut Project, args: &Args) -> Result<Answer> {
    let (old, new) = (args.text("state").unwrap_or_default(), args.text("name").unwrap_or_default());
    let file = p.file_of_state(old, args.text("file"))?;
    p.rename_state(&file, old, new)?;
    let said = p.scripts_that_say(old);
    let warnings = if said.is_empty() {
        vec![]
    } else {
        vec![format!(
            "scripts say '{old}' too and stay as they are, look whether they mean this state: {}",
            said.join(", ")
        )]
    };
    Ok(Answer { warnings, ..Answer::with("file", json!(file)) })
}
fn cutscene_key(p: &mut Project, args: &Args) -> Result<Answer> {
    let three = |name: &str| -> Option<[f64; 3]> {
        let all: Vec<f64> = args.get(name)?.as_array()?.iter().filter_map(Value::as_f64).collect();
        all.try_into().ok()
    };
    let (Some(pos), Some(look)) = (three("pos"), three("look")) else {
        ensure!(
            three("pos").is_none() && three("look").is_none(),
            "pos and look belong together, one of them is missing"
        );
        anyhow::bail!(
            "no game is running whose view could be taken. Start it with 'skald dev --headless' and choose the view \
             with 'skald look', or give --pos and --look"
        );
    };
    let view = View { pos, look, fov: args.number("fov") };
    let said = p.cutscene_key(args.text("name").unwrap_or_default(), args.number("at"), args.yes("new"), &view)?;
    Ok(Answer { more: said.as_object().cloned().unwrap_or_default(), ..Answer::default() })
}
