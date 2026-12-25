use super::Rules;
use skald_packages::{Packages, source::Asked};
use std::{collections::BTreeMap, fs, path::PathBuf};

const LAMP: &str = "[thing.lamp]\nmatch = \"tag:lamp\"\nfields = { lit = \"yes/no\" }\n[state]\nnight = \"yes/no\"\n\
                    [message.lamp_switch]\nfrom = \"client\"\n";

struct Place(PathBuf);
impl Place {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-net-parts-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(dir.join("game")).unwrap();
        Self(dir)
    }
    fn put(&self, path: &str, text: &str) -> &Self {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        self
    }
    fn package(&self, name: &str, head: &str, rules: &str) -> &Self {
        self.put(&format!("packages/{name}/package.toml"), &format!("{head}name = \"{name}\"\nversion = \"1.0.0\"\n"));
        self.put(&format!("packages/{name}/net/lamps.toml"), rules)
    }
    fn packs(&self, names: &[&str]) -> Packages {
        let wanted: String = names.iter().map(|n| format!("{n} = \"1\"\n")).collect();
        let wanted: BTreeMap<String, Asked> = toml::from_str(&wanted).unwrap();
        Packages::load(&self.0, &self.0.join("game"), &wanted).unwrap()
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}
fn wrong(text: &str, packs: &Packages) -> String {
    Rules::with_packages(text, packs).err().map(|e| format!("{e:#}")).unwrap_or_default()
}
fn has(rules: &Rules, message: &str) -> bool {
    rules.messages.iter().any(|m| m.name == message)
}

#[test]
fn a_package_brings_rules_and_the_game_wins() {
    let place = Place::new("wins");
    let packs = place.package("lamps", "", LAMP).packs(&["lamps"]);
    let rules = Rules::with_packages("with = [\"lamps\", \"goods\"]", &packs).unwrap();
    assert!(has(&rules, "lamp_switch") && has(&rules, "goods_ask"));
    assert!(rules.state().fields.iter().any(|f| f.name == "night"));

    let own = "with = [\"lamps\"]\n[message.lamp_switch]\nargs = [\"yes/no\"]";
    let rules = Rules::with_packages(own, &packs).unwrap();
    assert!(rules.messages.iter().any(|m| m.name == "lamp_switch" && m.args.len() == 1));

    place.put("game/net/lamps.toml", "[message.lamp_own]");
    let rules = Rules::with_packages("with = [\"lamps\"]", &packs).unwrap();
    assert!(has(&rules, "lamp_own") && !has(&rules, "lamp_switch"));
}
#[test]
fn a_package_replaces_a_part_of_the_engine() {
    let place = Place::new("replaces");
    place.package("lamps", "", LAMP).put("packages/lamps/net/goods.toml", "[message.goods_mine]");
    let packs = place.packs(&["lamps"]);
    let e = wrong("with = [\"goods\"]", &packs);
    assert!(e.contains("the package 'lamps' and the engine both have the rule file 'goods'"), "{e}");
    place.put("game/game.toml", "[replaces]\n\"net/goods\" = \"lamps\"");
    let rules = Rules::with_packages("with = [\"goods\"]", &packs).unwrap();
    assert!(has(&rules, "goods_mine") && !has(&rules, "goods_ask"));
}
#[test]
fn the_same_rules_in_two_packages_are_an_error_that_names_both() {
    let place = Place::new("both");
    let packs = place.package("lamps", "", LAMP).package("lights", "", LAMP).packs(&["lamps", "lights"]);
    let e = wrong("with = [\"lamps\"]", &packs);
    assert!(e.contains("'lamps' and 'lights' both bring net/lamps.toml") && e.contains("net/ of the game"), "{e}");
    assert!(packs.clashes().iter().any(|c| c.contains("rule file 'lamps'")), "{:?}", packs.clashes());
    place.put("game/net/lamps.toml", "");
    assert_eq!((wrong("with = [\"lamps\"]", &packs), packs.clashes()), (String::new(), vec![]));

    let place = Place::new("keys");
    place.package("lamps", "", LAMP).put("packages/lamps/net/more.toml", LAMP);
    let packs = place.packs(&["lamps"]);
    let e = wrong("with = [\"lamps\", \"more\"]", &packs);
    assert!(e.contains("'lamps' and 'more' both bring [thing.lamp]"), "{e}");
}
#[test]
fn mistakes_in_the_rules_of_a_package_are_named() {
    let place = Place::new("mistakes");
    let packs = place.package("lamps", "", "players = 3").packs(&["lamps"]);
    let e = wrong("with = [\"lamps\"]", &packs);
    assert!(e.contains("lamps.toml") && e.contains("players"), "{e}");
    place.package("lamps", "", "[thing.lamp]\nmatch = \"lamp\"");
    let e = wrong("with = [\"lamps\"]", &packs);
    assert!(e.contains("lamps.toml") && e.contains("[thing.lamp]") && e.contains("tag:"), "{e}");
    let e = wrong("with = [\"lampen\"]", &packs);
    assert!(e.contains("no part 'lampen'. Possible: goods, lamps, match"), "{e}");
    let e = wrong("with = [\"../../secret\"]", &packs);
    assert!(e.contains("'net/../../secret.toml' does not name a file of the game"), "{e}");
}
#[test]
fn a_package_says_that_its_rules_use_the_network() {
    let place = Place::new("silent");
    let packs = place.package("lamps", "format = 2\n", LAMP).packs(&["lamps"]);
    let e = wrong("with = [\"lamps\"]", &packs);
    assert!(e.contains("the package 'lamps' brings net/lamps.toml without saying"), "{e}");
    let packs = place.package("lamps", "format = 2\nuses = [\"network\"]\n", LAMP).packs(&["lamps"]);
    assert_eq!(wrong("with = [\"lamps\"]", &packs), "");
}
