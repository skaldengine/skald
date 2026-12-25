use super::{R, error::bad, require::owner};
use mlua::Lua;
use skald_packages::{Package, Packages};
use std::{borrow::Cow, fmt};

static MODULES: [&str; 25] = [
    "goods",
    "match",
    "match/board",
    "match/board/bag",
    "match/board/hall",
    "match/board/heard",
    "match/client",
    "match/crew",
    "match/drive",
    "match/fair",
    "match/flow",
    "match/hits",
    "match/honours",
    "match/lobby",
    "match/loot",
    "match/news",
    "match/online",
    "match/places",
    "match/ranks",
    "match/replay",
    "match/server",
    "match/trials",
    "match/veil",
    "net",
    "race/online",
];

struct Limited(Packages);

pub(super) fn register(lua: &Lua, packs: &Packages) {
    if packs.list.iter().any(is_silent) {
        lua.set_app_data(Limited(packs.clone()));
    }
}
pub(super) fn lift(lua: &Lua) {
    lua.remove_app_data::<Limited>();
}
pub(super) fn brings(module: &str) -> bool {
    module.strip_prefix("skald/").is_some_and(|m| MODULES.contains(&m))
}
pub(super) fn allow(lua: &Lua, call: fmt::Arguments) -> R<()> {
    let limited = lua.app_data_ref::<Limited>();
    let Some(Limited(packs)) = limited.as_deref() else { return Ok(()) };
    let file = caller(lua).filter(|f| !f.starts_with("skald/"));
    let Some(p) = file.and_then(|f| owner(packs, &f)).filter(|p| is_silent(p)) else { return Ok(()) };
    bad(format!(
        "{call}: the package '{}' uses the network without saying so. Write uses = [\"network\"] above [needs] in {}",
        p.info.name,
        p.dir.join("package.toml").display()
    ))
}
fn is_silent(p: &Package) -> bool {
    !p.info.may_use_network()
}
fn caller(lua: &Lua) -> Option<String> {
    let source = |level| lua.inspect_stack(level, |d| d.source().source.map(Cow::into_owned));
    let mut names = (1..).map_while(source).flatten();
    names.find(|n| n.ends_with(".luau")).map(|n| n.trim_start_matches('=').to_string())
}

#[cfg(test)]
mod tests {
    use super::{super::files::all_std, MODULES, brings};
    use std::collections::BTreeSet;

    const ONLY_ASK: [&str; 3] = ["skald/players", "skald/mount", "skald/traverse"];

    fn asks(text: &str, module: &str) -> bool {
        let mut code = text.lines().map(|l| l.split("--").next().unwrap_or_default());
        let named = [format!("require(\"{module}\")"), format!("require(\"@{module}\")")];
        code.any(|l| named.iter().any(|n| l.contains(n.as_str())))
    }
    #[test]
    fn every_module_that_brings_the_network_is_in_the_list() {
        let mut found = BTreeSet::from(["skald/net"]);
        loop {
            let rest = all_std().filter(|(n, _)| !found.contains(n) && !ONLY_ASK.contains(n));
            let new: Vec<_> = rest.filter(|(_, text)| found.iter().any(|m| asks(text, m))).map(|(n, _)| *n).collect();
            if new.is_empty() {
                break;
            }
            found.extend(new);
        }
        let listed: BTreeSet<_> = MODULES.iter().map(|m| format!("skald/{m}")).collect();
        assert_eq!(found.iter().map(|m| m.to_string()).collect::<BTreeSet<_>>(), listed);
        assert!(brings("skald/match") && !brings("skald/players") && !brings("match"));
    }
    #[test]
    fn who_opens_the_network_without_a_module_is_known() {
        let opens = |text: &str| text.lines().any(|l| l.split("--").next().unwrap_or_default().contains("_net"));
        let word = |text: &str| opens(&text.replace("by_net", ""));
        let all: Vec<_> = all_std().filter(|(_, text)| word(text)).map(|(n, _)| *n).collect();
        assert!(all.iter().all(|n| *n == "skald/net" || ONLY_ASK.contains(n)), "{all:?}");
    }
}
