mod common;

use common::{Plain, case};
use skald_screen::{Look, Screen, Size, Stage, read};
use toml::Table;

fn faults(text: &str) -> Vec<String> {
    match read("screens/x.toml", text) {
        Ok(_) => vec![],
        Err(f) => f.0.iter().map(|f| f.to_string()).collect(),
    }
}
#[track_caller]
fn wrong(text: &str, line: usize, part: &str) {
    let all = faults(text);
    let start = format!("screens/x.toml, line {line}: ");
    assert!(all.iter().any(|f| f.starts_with(&start) && f.contains(part)), "'{part}' in line {line} of {all:#?}");
    assert!(all.iter().all(|f| !f.contains('\n')), "{all:?}");
}
fn boxed(inner: &str) -> String {
    format!("[[block]]\nname = \"a\"\nkind = \"column\"\n\n[[block]]\nname = \"a/b\"\n{inner}")
}

#[test]
fn a_file_that_is_no_screen() {
    wrong("", 1, "there is no [[block]] yet");
    wrong("[screen\nmodal = true", 1, "not valid TOML");
    wrong("[[block]]\nname = \"a\"\nname = \"b\"", 3, "not valid TOML");
    wrong("[scren]\nmodal = true\n[[block]]\nname = \"a\"\nkind = \"row\"", 1, "there is no 'scren'");
    wrong("screen = 3", 1, "write [screen]");
    wrong("[block]\nname = \"a\"", 1, "write [[block]]");
    wrong("[screen]\nmodel = true\n[[block]]\nname = \"a\"\nkind = \"row\"", 2, "probably 'modal' is meant");
    wrong("[screen]\nanchor = \"middle\"\n[[block]]\nname = \"a\"\nkind = \"row\"", 2, "\"bottom left\"");
}
#[test]
fn blocks_that_stand_wrong() {
    wrong("[[block]]\nkind = \"row\"", 1, "has no name");
    wrong("[[block]]\nname = \"a\"", 1, "has no kind");
    wrong("[[block]]\nname = \"a b\"\nkind = \"row\"", 2, "is no name");
    wrong("[[block]]\nname = \"a\"\nkind = \"buton\"", 3, "probably button");
    wrong(&boxed("kind = \"row\"\n[[block]]\nname = \"a/b\"\nkind = \"row\""), 9, "two blocks named 'a/b'");
    wrong(&boxed("kind = \"row\"\n[[block]]\nname = \"a/c/d\"\nkind = \"row\""), 8, "belongs into 'a/c'");
    wrong(&boxed("kind = \"rule\"\n[[block]]\nname = \"a/b/d\"\nkind = \"row\""), 8, "is a rule and cannot hold");
    wrong(&boxed("kind = \"row\"\n[[block]]\nname = \"c\"\nkind = \"row\""), 8, "one outermost block");
    wrong(&boxed("kind = \"list\"\neach = \"goods\""), 5, "exactly one block");
}
#[test]
fn keys_that_are_wrong() {
    wrong(&boxed("kind = \"text\""), 5, "needs the key 'text'");
    wrong(&boxed("kind = \"text\"\ntext = \"x\"\nstlye = \"body\""), 9, "probably 'style' is meant");
    wrong(&boxed("kind = \"text\"\ntext = \"x\"\npad = 4"), 9, "is a text, and 'pad' belongs to column");
    wrong(&boxed("kind = \"text\"\ntext = 4"), 8, "text of 'a/b' has to be a text");
    wrong(&boxed("kind = \"row\"\nw = \"half\""), 8, "\"50%\" or \"grow\"");
    wrong(&boxed("kind = \"row\"\npad = [1, 2, 3]"), 8, "a list of 2 or a list of 4");
    wrong(&boxed("kind = \"row\"\nfill = [1, 0, 0]"), 8, "four numbers");
    wrong(&boxed("kind = \"row\"\non = 3"), 8, "the name of a function");
    wrong(&boxed("kind = \"row\"\nenter = { z = 3 }"), 8, "only x, y, scale, time, delay");
    wrong(&boxed("kind = \"grid\"\ncols = 0"), 8, "a whole number from 1");
}
#[test]
fn names_in_braces_that_are_wrong() {
    wrong(&boxed("kind = \"text\"\ntext = \"{coins * 2}\""), 8, "needs a ','");
    wrong(&boxed("kind = \"text\"\ntext = \"{coins\""), 8, "lacks a '}'");
    wrong(&boxed("kind = \"text\"\ntext = \"{n, plural, one {a}}\""), 8, "'other'");
    wrong(&boxed("kind = \"row\"\nw = \"{wide} px\""), 8, "nothing beside it");
    let shown = |more: &str| boxed(&format!("kind = \"text\"\ntext = \"{{coins}}\"\n{more}"));
    assert!(faults(&shown("[preview]\ncoins = 3")).is_empty());
    wrong(&shown("[preview]\ncoin = 3"), 8, "[preview] has only coin");
    let list = "kind = \"list\"\neach = \"goods\"\n[[block]]\nname = \"a/b/c\"\nkind = \"text\"\ntext = \"{title}\"\n";
    assert!(faults(&boxed(&format!("{list}[[preview.goods]]\ntitle = \"Bread\""))).is_empty());
    wrong(&boxed(&format!("{list}[[preview.goods]]\nname = \"Bread\"")), 12, "'title'");
    wrong(&boxed(&format!("{list}[preview]\ngoods = 3\ntitle = \"\"")), 8, "is not a list");
}
#[test]
fn values_for_small_screens_that_are_wrong() {
    wrong(&boxed("kind = \"row\"\nnarrow = { text = \"x\" }"), 8, "cannot change 'text'");
    wrong(&boxed("kind = \"row\"\nnarrow = { kind = \"text\" }"), 8, "a row into a column");
    wrong(&boxed("kind = \"row\"\nnarrow = { gup = 3 }"), 8, "probably 'gap' is meant");
}

fn stage() -> Stage {
    Stage::new(Plain::look(), Size::new(1920, 1080)).unwrap()
}
fn shown(s: &Screen) -> String {
    stage().show(s, &Table::new()).unwrap_err().to_string()
}
#[test]
fn a_script_hears_what_it_lacks() {
    let s = stage();
    s.add(&case("stall").read()).unwrap();
    let says = |code: &str, text: &str| {
        let e = s.run(&format!("local U = require('skald/ui') {code}")).unwrap_err().to_string();
        assert!(e.contains(text) && !e.contains('\n'), "{e}");
    };
    says("U.show('stall', U.screen('stall', {}))", "screens/stall.toml calls 'buy', but U.screen(\"stall\", …) has no");
    says("U.show('shop', U.screen('shop', {}))", "screens/shop.toml is not here");
}
#[test]
fn what_ui_toml_lacks_is_named() {
    let one = |inner: &str| shown(&read("screens/x.toml", &format!("[[block]]\nname = \"a\"\n{inner}")).unwrap());
    let colour = one("kind = \"column\"\nfill = \"pink\"");
    assert!(colour.contains("screens/x.toml: ui.toml has no color 'pink'"), "{colour}");
    let style = one("kind = \"text\"\ntext = \"x\"\nstyle = \"huge\"");
    assert!(style.contains("no style 'huge'"), "{style}");
    let picture = one("kind = \"image\"\nimage = \"cat\"");
    assert!(picture.contains("no picture 'cat'"), "{picture}");
    let look = one("kind = \"column\"\nbox = \"wood\"");
    assert!(look.contains("no [box.wood]"), "{look}");
    assert!(Plain::look().style("title").is_some());
}
