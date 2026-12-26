use super::{
    Action, Answer, Arg, Args, Effect, Kind,
    object::{first, pairs, what},
    table::SOME,
};
use crate::{
    Project,
    arrange::Edge,
    project::{Chance, Order, Standing},
};
use anyhow::{Result, ensure};

const AXIS: Arg = Arg::must("axis", Kind::Choice(&["x", "y", "z"]), "x is to the right, y up, z to the back");

pub(super) const ALIGN: Action = Action {
    name: "object.align",
    help: "Line objects up with the first one, by the real sizes of their models",
    args: &[
        SOME,
        AXIS,
        Arg::flag("to", Kind::Choice(&["low", "middle", "high"]), "Which side of them, usually the middle"),
    ],
    effect: Effect::Changes,
    run: Some(align),
};
pub(super) const SPREAD: Action = Action {
    name: "object.spread",
    help: "Leave equal gaps between objects of any size, the two outer ones stay",
    args: &[
        SOME,
        AXIS,
        Arg::flag("gap", Kind::Number, "Metres between them: the first stays, the others follow as named. 0 stacks"),
    ],
    effect: Effect::Changes,
    run: Some(spread),
};
pub(super) const GROUND: Action = Action {
    name: "object.ground",
    help: "Set objects down onto what is below them, by the real shapes of their models",
    args: &[
        SOME,
        Arg::may("with", Kind::Pairs, "How many metres each one goes down, measured in the scene if left out"),
    ],
    effect: Effect::Changes,
    run: Some(ground),
};
pub(super) const VARY: Action = Action {
    name: "object.vary",
    help: "Turn and size each object a little differently, so that a row does not look copied",
    args: &[
        SOME,
        Arg::flag("turn", Kind::Number, "At most so many degrees to either side, 180 for any direction"),
        Arg::flag("scale", Kind::Number, "At most so much smaller or larger, 0.2 for 20 %"),
        Arg::flag("seed", Kind::Number, "Another number gives another result, the same one repeats it"),
    ],
    effect: Effect::Changes,
    run: Some(vary),
};

impl Project {
    pub fn models_to_measure(&mut self, name: &str, args: &Args) -> Result<Vec<String>> {
        if !matches!(name, "object.align" | "object.spread") {
            return Ok(vec![]);
        }
        let what = what(args);
        let stage = self.stage(args.text("scene"), first(&what))?;
        self.models_in(&stage, &what)
    }
    pub fn objects_to_ground(&mut self, name: &str, args: &Args) -> Result<Option<(String, Vec<Standing>)>> {
        if name != "object.ground" || args.get("with").is_some() {
            return Ok(None);
        }
        let what = what(args);
        let stage = self.stage(args.text("scene"), first(&what))?;
        self.standing(&stage, &what).map(Some)
    }
}
fn axis(args: &Args) -> usize {
    ["x", "y", "z"].iter().position(|a| args.text("axis") == Some(*a)).unwrap_or_default()
}
fn arrange(p: &mut Project, args: &Args, order: &Order) -> Result<Answer> {
    let what = what(args);
    let stage = p.stage(args.text("scene"), first(&what))?;
    let warnings = p.arrange_objects(&stage, &what, axis(args), order)?;
    Ok(Answer { warnings, ..Answer::default() })
}
fn align(p: &mut Project, args: &Args) -> Result<Answer> {
    let edge = match args.text("to") {
        Some("low") => Edge::Low,
        Some("high") => Edge::High,
        _ => Edge::Mid,
    };
    arrange(p, args, &Order::Line(edge))
}
fn spread(p: &mut Project, args: &Args) -> Result<Answer> {
    arrange(p, args, &args.number("gap").map_or(Order::Even, |gap| Order::Gap(gap as f32)))
}
fn ground(p: &mut Project, args: &Args) -> Result<Answer> {
    let (what, by) = (what(args), pairs(args));
    ensure!(!by.is_empty(), "say how many metres each object goes down, for example lamp=0.5");
    let stage = p.stage(args.text("scene"), first(&what))?;
    let warnings = p.ground_objects(&stage, &what, &by)?;
    Ok(Answer { warnings, ..Answer::default() })
}
fn vary(p: &mut Project, args: &Args) -> Result<Answer> {
    let what = what(args);
    let number = |name: &str| args.number(name).unwrap_or(0.0);
    let by = Chance { turn: number("turn"), scale: number("scale"), seed: number("seed").max(0.0) as u64 };
    let stage = p.stage(args.text("scene"), first(&what))?;
    p.vary_objects(&stage, &what, &by).map(|()| Answer::default())
}
