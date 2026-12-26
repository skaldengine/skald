use super::{add, clean, fetch, find, list, new, own, remove, shop::Shop, trial, update};
use Effect::{Changes, Reads, Runs};
use skald_edit::actions::{Action, Arg, Effect, Kind};

const NAME: Arg = Arg::must("name", Kind::Text, "Name of the package");
const YES: Arg = Arg::flag("yes", Kind::YesNo, "The user has seen where the packages come from and what they use");
const UNTESTED: Arg = Arg::flag("untested", Kind::YesNo, "Also take versions made for another Skald than this one");

pub static ALL: &[Action<Shop>] = &[
    Action {
        name: "package.search",
        help: "Find packages that suit this Skald",
        args: &[
            Arg::may("text", Kind::Texts, "Words in the name, the title, the description or the tags"),
            Arg::flag("kind", Kind::Choice(&["package", "example"]), "Packages, or examples: skald new --example"),
            Arg::flag("tag", Kind::Text, "Only with this tag"),
            Arg::flag("from", Kind::Text, "Only from this list of [registries], 'skald' is the public one"),
            Arg::flag("all", Kind::YesNo, "Also those that do not suit this Skald, and why"),
        ],
        effect: Reads,
        run: Some(find::search),
    },
    Action {
        name: "package.show",
        help: "Show what a package brings, needs and uses, its versions and where its text to read lies",
        args: &[NAME, Arg::flag("from", Kind::Text, "The list of [registries] it is in")],
        effect: Reads,
        run: Some(find::show),
    },
    Action {
        name: "package.list",
        help: "List the packages of the game with their versions, and the package folders beside it",
        args: &[],
        effect: Reads,
        run: Some(list::list),
    },
    Action {
        name: "package.add",
        help: "Take packages into the game: from the list, from Git or from a folder",
        args: &[
            Arg::must("what", Kind::Texts, "racing, racing@1.1, https://github.com/mira/fog or ../tools"),
            Arg::flag("tag", Kind::Text, "The tag of an address, for example v0.4.0"),
            Arg::flag("rev", Kind::Text, "The commit of an address"),
            Arg::flag("name", Kind::Text, "Name of the package at an address, if the address does not say it"),
            Arg::flag("from", Kind::Text, "The list of [registries] it is in"),
            UNTESTED,
            YES,
        ],
        effect: Changes,
        run: Some(add::add),
    },
    Action {
        name: "package.remove",
        help: "Take a package out of the game, and what only it needed",
        args: &[NAME, Arg::flag("anyway", Kind::YesNo, "Even if the game still uses something of it")],
        effect: Changes,
        run: Some(remove::remove),
    },
    Action {
        name: "package.update",
        help: "Take the newest versions that game.toml allows",
        args: &[
            Arg::may("name", Kind::Text, "Only this package"),
            Arg::flag("major", Kind::YesNo, "Also versions that game.toml does not allow yet, and write them there"),
            UNTESTED,
            YES,
        ],
        effect: Changes,
        run: Some(update::update),
    },
    Action {
        name: "package.why",
        help: "Say why a package is in the game",
        args: &[NAME],
        effect: Reads,
        run: Some(list::why),
    },
    Action {
        name: "package.own",
        help: "Copy a package into the game to change it there",
        args: &[NAME, Arg::flag("back", Kind::YesNo, "Take the published one again, if nothing was changed")],
        effect: Changes,
        run: Some(own::own),
    },
    Action {
        name: "package.fetch",
        help: "Load the packages of packages.lock that are not on this computer yet",
        args: &[UNTESTED, YES],
        effect: Changes,
        run: Some(fetch::fetch),
    },
    Action {
        name: "package.clean",
        help: "List the loaded packages that no known game uses, and delete them",
        args: &[Arg::flag("apply", Kind::YesNo, "Delete them, without it they are only listed")],
        effect: Runs,
        run: Some(clean::clean),
    },
    Action {
        name: "package.new",
        help: "Create packages/<name>: a small package that works, to begin from",
        args: &[NAME],
        effect: Runs,
        run: Some(new::new),
    },
    Action {
        name: "package.check",
        help: "Check a package alone: files, example scenes, and the bots that play them",
        args: &[NAME, YES],
        effect: Runs,
        run: Some(trial::check),
    },
];
