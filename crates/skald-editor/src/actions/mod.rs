mod play;
mod run;
pub mod ways;

use crate::Editor;
use Effect::{Changes, Reads, Shows};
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
        help: "Take a picture of the whole window of the editor",
        args: &[],
        effect: Reads,
        run: Some(run::drawn),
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
        args: &[Arg::may("inside", Kind::Text, "Only this window or bar, for example Inspector")],
        effect: Reads,
        run: Some(run::drawn),
    },
    Action {
        name: "editor.commands",
        help: "List everything the menus, keys and windows of the editor do, each with its command",
        args: &[Arg::may("find", Kind::Text, "Only those with this word")],
        effect: Reads,
        run: Some(play::commands),
    },
    Action {
        name: "editor.run",
        help: "Press a button of the editor that only shows something: a view, a window, a tool",
        args: &[Arg::must("id", Kind::Text, "Its id from 'editor commands', for example view.top or prefab.open")],
        effect: Shows,
        run: Some(play::go),
    },
    Action {
        name: "editor.play",
        help: "Play the open scene in the editor, or let it go on after a pause",
        args: &[Arg::flag("from", Kind::Choice(&["scene", "camera"]), "camera puts the hero where the view is")],
        effect: Shows,
        run: Some(play::play),
    },
    Action {
        name: "editor.pause",
        help: "Hold the game that plays in the editor",
        args: &[],
        effect: Shows,
        run: Some(play::pause),
    },
    Action {
        name: "editor.step",
        help: "Hold the game and let it go on by some frames, 60 are a second",
        args: &[
            Arg::flag("frames", Kind::Number, "Usually 1"),
            Arg::flag("seconds", Kind::Number, "Instead of frames"),
        ],
        effect: Shows,
        run: Some(play::step),
    },
    Action {
        name: "editor.stop",
        help: "Stop the game and go back to editing",
        args: &[],
        effect: Shows,
        run: Some(play::stop),
    },
    Action {
        name: "editor.changes",
        help: "List what was changed while the game ran, numbered",
        args: &[],
        effect: Reads,
        run: Some(play::changes),
    },
    Action {
        name: "editor.keep",
        help: "Take over what was changed while the game ran, and drop the rest",
        args: &[Arg::may(
            "numbers",
            Kind::Texts,
            "Only these from 'editor changes', for example 1,3. Without them all",
        )],
        effect: Changes,
        run: Some(play::keep),
    },
    Action {
        name: "editor.discard",
        help: "Drop everything that was changed while the game ran",
        args: &[],
        effect: Changes,
        run: Some(play::discard),
    },
];
