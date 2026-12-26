mod run;

use crate::Editor;
use Effect::{Reads, Shows};
use skald_edit::actions::{Action, Arg, Effect, Kind};

const WHAT: Arg =
    Arg::must("what", Kind::Addresses, "Objects of the open scene, selected means what the human has selected");

pub static ALL: &[Action<Editor>] = &[
    Action {
        name: "editor.state",
        help: "Say what the human sees and has selected, whether the game plays, and how changes of agents are treated",
        args: &[],
        effect: Reads,
        run: Some(run::state),
    },
    Action {
        name: "editor.look",
        help: "Take the picture the human sees right now",
        args: &[],
        effect: Reads,
        run: None,
    },
    Action {
        name: "editor.select",
        help: "Select objects for the human",
        args: &[WHAT],
        effect: Shows,
        run: Some(run::select),
    },
    Action {
        name: "editor.show",
        help: "Select objects and move the view of the human to them",
        args: &[WHAT],
        effect: Shows,
        run: Some(run::show),
    },
    Action {
        name: "editor.open",
        help: "Open a file for the human in the window made for it",
        args: &[Arg::must("place", Kind::Text, "File of the game, also with a line: scripts/start.luau:12")],
        effect: Shows,
        run: Some(run::open),
    },
    Action {
        name: "editor.windows",
        help: "Describe what the windows show, as a tree of elements",
        args: &[Arg::may("inside", Kind::Text, "Only this window, bar or group")],
        effect: Reads,
        run: None,
    },
];
