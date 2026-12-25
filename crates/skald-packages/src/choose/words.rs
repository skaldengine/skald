use super::{
    search::Need,
    shelf::{Candidate, Shelf, Standing},
    *,
};
use crate::manifest::Kind;

pub fn plain(text: &str) -> String {
    let clean: String = text.trim().chars().map(|c| if c.is_control() { ' ' } else { c }).take(300).collect();
    clean.trim_end_matches(['.', ' ']).to_string()
}
pub fn place(origin: &Origin) -> String {
    match origin {
        Origin::Skald => "the list of Skald".into(),
        Origin::Registry(name) => format!("the list '{name}'"),
        Origin::Git(address) => format!("git {address}"),
        Origin::Folder => "its folder".into(),
    }
}
pub fn who(name: &str, need: &Need) -> String {
    let name = plain(name);
    match (need.by, need.wish) {
        (None, Some(wish)) => format!("game.toml asks for {name} {wish}"),
        (None, None) => format!("game.toml names {}", place(&need.from)),
        (Some(by), Some(wish)) => format!("{by} needs {name} {wish}"),
        (Some(by), None) => format!("{by} needs {name}"),
    }
}
fn tightest<'n, 'a>(needs: &'n [Need<'a>]) -> &'n Need<'a> {
    let floor = |n: &Need| n.wish.map(Wish::floor);
    needs.iter().rev().max_by_key(|n| floor(n)).unwrap_or(&needs[0])
}
pub fn no_list(name: &str, origin: &Origin, needs: &[Need]) -> String {
    let who = who(name, tightest(needs));
    match origin {
        Origin::Registry(list) => format!(
            "{who} from the list '{list}', which is not loaded. Its address belongs under [registries]: {list} = \
             \"https://…/index.json\""
        ),
        _ => format!("{who}, but {} is not loaded yet. Load it once with a connection", place(origin)),
    }
}
pub fn missing(name: &str, origin: &Origin, needs: &[Need], elsewhere: bool) -> String {
    let need = tightest(needs);
    let (who, place, name) = (who(name, need), place(origin), plain(name));
    let version = need.wish.map(Wish::to_string).unwrap_or_default();
    if elsewhere {
        return format!(
            "{who}, but {place} does not have it. The list of Skald has a package of this name: if it is the right \
             one, write {name} = \"{version}\" into [packages] of game.toml"
        );
    }
    format!(
        "{who}, but {place} does not have it. Look at the name, or write into [packages] of game.toml where it comes \
         from"
    )
}
pub fn no_package(name: &str, kind: &Kind, needs: &[Need]) -> String {
    let need = tightest(needs);
    let who = who(name, need);
    let end = match need.by {
        None => "Take it out of [packages]".into(),
        Some(by) => format!("Remove {by}"),
    };
    match kind {
        Kind::Other(kind) => {
            format!("{who}, but this Skald does not know packages of the kind '{}', take a newer Skald", plain(kind))
        }
        _ => format!("{who}, but that is an example and not a package. {end}"),
    }
}
pub fn not_found(name: &str, asked: Option<&Asked>) -> String {
    match asked {
        Some(Asked::Git { address, .. }) => {
            format!("game.toml names git {address} for {name}, which is not loaded yet. Load it once with a connection")
        }
        Some(Asked::Folder(path)) => {
            format!("game.toml names the folder {path} for {name}, but there is no package in it")
        }
        _ => format!("the folder of {name} has no package in it"),
    }
}
pub fn changed(name: &str, version: Version, origin: &Origin) -> String {
    format!(
        "{name} {version} from {} is not the one in packages.lock, its sum is another. A published version never \
         changes: do not use it before its author has explained this",
        place(origin)
    )
}
pub fn gone(name: &str, version: Version, origin: &Origin) -> String {
    format!(
        "{name} {version} is in packages.lock, but {} does not have this version. Load the list again, or take \
         another version with skald package update {name}",
        place(origin)
    )
}
pub fn barred(name: &str, c: &Candidate) -> String {
    let version = c.version;
    format!(
        "{name} {version} in packages.lock is blocked: {}. Take another version with skald package update {name}, or \
         write allow_blocked = [\"{name} {version}\"] at the top of game.toml",
        plain(c.blocked.unwrap_or_default())
    )
}
pub fn too_many() -> String {
    format!("the packages of this game need more than {MOST} others, that cannot be right")
}
pub fn given_up() -> String {
    "the search for versions that go together was given up, there are too many ways to try. Ask for newer versions in \
     [packages] of game.toml, then fewer are left"
        .into()
}
pub fn two_places(name: &str, a: &Need, b: &Need) -> String {
    let by = |n: &Need| n.by.unwrap_or("game.toml").to_string();
    let (first, second) = (place(&a.from), place(&b.from));
    format!(
        "{} takes {name} from {first}, {} from {second}. Write into [packages] of game.toml which one counts",
        by(a),
        by(b)
    )
}
pub fn clash(name: &str, a: &Need, b: &Need) -> String {
    let floor = |n: &Need| n.wish.map(Wish::floor);
    let (high, low) = if floor(b) > floor(a) { (b, a) } else { (a, b) };
    let wish = |n: &Need| n.wish.map(Wish::to_string).unwrap_or_default();
    let write = |n: &Need| format!("Write {name} = \"{}\" into [packages] of game.toml", wish(n));
    match (high.by, low.by) {
        (Some(by), None) => {
            format!("{}, but {}. {} or remove {by}", who(name, low), who(name, high), write(high))
        }
        (None, Some(by)) => {
            format!("{}, but {}. {} or wait for a newer {by}", who(name, high), who(name, low), write(low))
        }
        (_, by) => format!(
            "{}, but {}. Remove one of them or wait for a newer {}",
            who(name, high),
            who(name, low),
            by.unwrap_or_default()
        ),
    }
}
pub fn apart(name: &str, need: &Need) -> String {
    format!("{}, which does not go together with the other packages", who(name, need))
}
pub fn nothing(shelf: &Shelf, name: &str, needs: &[Need], all: &[Candidate]) -> String {
    let suits: Vec<_> = all.iter().filter(|c| needs.iter().all(|n| n.takes(c.version))).collect();
    let need = tightest(needs);
    let start = who(name, need);
    let Some(first) = suits.iter().min_by_key(|c| hope(shelf, name, c)) else {
        return none_suits(name, need, all);
    };
    let (version, have) = (first.version, shelf.question.skald);
    if shelf.barred(name, first) {
        return format!("{start}, but {name} {version} is blocked: {}", plain(first.blocked.unwrap_or_default()));
    }
    let other = format!("Take a newer Skald or another version of {name}");
    match (first.standing, first.withdrawn) {
        (Standing::TooNew(w), _) => {
            format!("{start}, but {name} {version} needs Skald {w} and this is {have}. {other}")
        }
        (Standing::Lacks(part), _) => format!(
            "{start}, but {name} {version} switches on '{}', which Skald {have} does not have. {other}",
            plain(part)
        ),
        (_, Some(why)) => format!("{start}, but {name} {version} was withdrawn: {}", plain(why)),
        (Standing::Untested(_), None) => {
            format!("{start}, but {}. Try it anyway with --untested", untested(name, first, have))
        }
        (Standing::Fits, None) => apart(name, need),
    }
}
fn hope(shelf: &Shelf, name: &str, c: &Candidate) -> u8 {
    match c.standing {
        _ if shelf.barred(name, c) => 3,
        _ if c.withdrawn.is_some() => 2,
        Standing::Untested(_) | Standing::Fits => 0,
        Standing::TooNew(_) | Standing::Lacks(_) => 1,
    }
}
fn none_suits(name: &str, need: &Need, all: &[Candidate]) -> String {
    let (start, place) = (who(name, need), place(&need.from));
    let Some(newest) = all.first() else { return format!("{start}, but {place} has no version of it yet") };
    if matches!(need.from, Origin::Skald | Origin::Registry(_)) {
        return format!("{start}, but {place} has none that suits, the newest is {}", newest.version);
    }
    let end = need.by.map_or("ask for another version".into(), |by| format!("remove {by}"));
    format!("{start}, but {place} has {}. Take a newer one or {end}", newest.version)
}
pub fn untested(name: &str, c: &Candidate, have: Version) -> String {
    let made = match c.standing {
        Standing::Untested(w) => w.to_string(),
        _ => "another version".into(),
    };
    format!("{name} {} was made for Skald {made} and nobody has tried it with {have}", c.version)
}
