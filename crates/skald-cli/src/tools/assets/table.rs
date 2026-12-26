use super::{add, find, source::Desk};
use Effect::{Changes, Reads};
use skald_edit::actions::{Action, Arg, Effect, Kind};

const KIND: Kind = Kind::Choice(&["model", "surface", "sky"]);

pub static ALL: &[Action<Desk>] = &[
    Action {
        name: "assets.search",
        help: "Find models, surfaces and skies of Poly Haven that are free for every use",
        args: &[
            Arg::may("text", Kind::Texts, "English words in the name, the tags or the description. All have to fit"),
            Arg::flag("kind", KIND, "Only models, only surfaces such as brick or mud, or only photographed skies"),
            Arg::flag("limit", Kind::Number, "How many are shown, 20 without it"),
            Arg::flag("picture", Kind::YesNo, "Also lay their pictures side by side into one, to choose from"),
            Arg::flag("small", Kind::YesNo, "Also say where the small picture of each lies on this computer"),
        ],
        effect: Reads,
        run: Some(find::search),
    },
    Action {
        name: "assets.add",
        help: "Load one of them into the game, and note in assets.toml who made it",
        args: &[
            Arg::must("name", Kind::Text, "The name that 'search' shows, for example ArmChair_01"),
            Arg::flag("size", Kind::Choice(&["1k", "2k", "4k"]), "Edge of the pictures, 2k without it"),
            Arg::flag("as", Kind::Text, "Name in the game: a–z, digits, _ and -"),
        ],
        effect: Changes,
        run: Some(add::add),
    },
    Action {
        name: "assets.list",
        help: "List what the game has from there, with its authors and licences",
        args: &[],
        effect: Reads,
        run: Some(find::list),
    },
];
