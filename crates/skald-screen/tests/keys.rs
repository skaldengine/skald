mod common;

use common::CASES;
use skald_screen::{Is, Kind, SCREEN, What, default, keys, read};
use std::collections::BTreeSet;

const GUIDE: &str = include_str!("../../../docs/en/screens.md");

#[test]
fn every_default_is_a_value_its_own_key_accepts() {
    for kind in Kind::ALL {
        for k in keys(*kind).into_iter().filter(|k| !kind.needs().contains(&k.name)) {
            let Some(v) = default(*kind, k.name) else { continue };
            let mut text = format!("[[block]]\nname = \"a\"\nkind = \"{kind}\"\n");
            for need in kind.needs() {
                text += &format!("{need} = {}\n", if *need == "value" { "0" } else { "\"new\"" });
            }
            text += &format!("{} = {v}\n", k.name);
            if *kind == Kind::List {
                text += "[[block]]\nname = \"a/b\"\nkind = \"space\"\n";
            }
            read("screens/x.toml", &text).unwrap_or_else(|e| panic!("{e}"));
        }
    }
    for k in SCREEN {
        let Some(v) = k.default() else { continue };
        let text = format!("[screen]\n{} = {v}\n[[block]]\nname = \"a\"\nkind = \"row\"\n", k.name);
        read("screens/x.toml", &text).unwrap_or_else(|e| panic!("{e}"));
    }
}
#[test]
fn the_guide_names_every_kind_and_every_key() {
    let mut all: BTreeSet<&str> = Kind::ALL.iter().map(|k| k.name()).collect();
    let mut add = |k: &skald_screen::Key| {
        all.insert(k.name);
        if let Is::Table(inner) = k.is {
            all.extend(inner.iter().map(|k| k.name));
        }
    };
    Kind::ALL.iter().flat_map(|k| keys(*k)).chain(SCREEN).for_each(&mut add);
    let missing: Vec<&str> = all.into_iter().filter(|n| !GUIDE.contains(&format!("`{n}`"))).collect();
    assert!(missing.is_empty(), "docs/en/screens.md does not name {missing:?}");
}
#[test]
fn the_examples_of_the_guide_are_screens() {
    let guide = GUIDE.replace("\r\n", "\n");
    let blocks: Vec<&str> =
        guide.split("```toml\n# screens/").skip(1).map(|t| t.split("```").next().unwrap()).collect();
    assert!(blocks.len() > 1);
    for b in blocks {
        let (name, text) = b.split_once('\n').unwrap();
        read(&format!("screens/{name}"), text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    }
}
#[test]
fn what_a_screen_needs_from_outside_is_known() {
    let of = |name: &str| CASES.iter().find(|c| c.name == name).unwrap().read();
    let list = |s: BTreeSet<String>| s.into_iter().collect::<Vec<_>>().join(" ");
    let chest = of("chest");
    assert_eq!(list(chest.named(What::Function)), "drop dust leave look note take turn");
    assert_eq!(list(chest.named(What::Picture)), "lid wood");
    assert_eq!(list(chest.named(What::Action)), "menu_more menu_ok");
    assert_eq!(list(chest.named(What::Box)), "page");
    assert_eq!(list(of("pause").named(What::Color)), "bad text");
    assert_eq!(list(of("hud").named(What::Value)), "armed health loaded spare tone weapon");
    let keys: Vec<String> = of("stall").phrases().into_iter().map(|p| p.key).collect();
    assert_eq!(keys[..2], ["screen.stall.stall.title", "screen.stall.stall.purse.coins"]);
    assert_eq!(keys.len(), 5);
}
