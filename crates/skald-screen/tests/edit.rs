mod common;

use common::CASES;
use skald_edit::Project;
use skald_screen::{Change, Kind, change, read};
use toml::Value;

const FILE: &str = "screens/shop.toml";
const TEXT: &str = "# The shop by the well
[screen]
modal = true   # takes the keys
dim = 0.4

# ---- the window
[[block]]
name = \"shop\"
kind = \"panel\"
w = 460        # as wide as the sign

# Its head
[[block]]
name = \"shop/head\"
kind = \"row\"

[[block]]
name = \"shop/head/title\"
kind = \"text\"
text = \"Shop\"  # short

# The way out
[[block]]
name = \"shop/leave\"
kind = \"button\"
text = \"Leave\"
on = \"close\"
focus = { scale = 1.1, line = \"accent\" }
";

fn set(block: &str, key: &str, value: impl Into<Value>) -> Change {
    Change::Set { block: block.into(), key: key.into(), value: Some(value.into()) }
}
fn after(all: &[Change]) -> String {
    change(FILE, TEXT, all).unwrap_or_else(|e| panic!("{e}"))
}
fn names(text: &str) -> Vec<String> {
    read(FILE, text).unwrap().blocks.into_iter().map(|b| b.name).collect()
}
#[track_caller]
fn refused(c: Change, part: &str) {
    let e = change(FILE, TEXT, &[c]).unwrap_err().to_string();
    assert!(e.contains(part), "{e}");
}

#[test]
fn a_value_changes_and_nothing_beside_it() {
    assert_eq!(after(&[]), TEXT);
    assert_eq!(after(&[set("shop", "w", 520)]), TEXT.replace("w = 460 ", "w = 520 "));
    assert_eq!(after(&[set("shop/head/title", "text", "Goods")]), TEXT.replace("\"Shop\"  #", "\"Goods\"  #"));
    assert_eq!(after(&[set("shop/leave", "focus.scale", 1.2)]), TEXT.replace("scale = 1.1", "scale = 1.2"));
    let dim = Change::Screen { key: "dim".into(), value: None };
    assert_eq!(after(&[dim]), TEXT.replace("dim = 0.4\n", ""));
    let new = after(&[set("shop/head", "gap", 12)]);
    assert_eq!(new, TEXT.replace("kind = \"row\"\n", "kind = \"row\"\ngap = 12\n"));
}
#[test]
fn every_file_stays_as_it_is_if_nothing_changes() {
    for c in &CASES {
        assert_eq!(change(FILE, c.toml, &[]).unwrap(), c.toml);
        let windows = c.toml.replace("\r\n", "\n").replace('\n', "\r\n");
        assert_eq!(change(FILE, &windows, &[]).unwrap(), windows);
    }
}
#[test]
fn blocks_come_go_and_move_with_their_comments() {
    let add = |block: &str, kind, after: Option<&str>| Change::Add {
        block: block.into(),
        kind,
        after: after.map(String::from),
    };
    let t = after(&[add("shop/buy", Kind::Button, Some("shop/head")), set("shop/buy", "on", "buy")]);
    assert_eq!(names(&t), ["shop", "shop/head", "shop/head/title", "shop/buy", "shop/leave"]);
    let new = "[[block]]\nname = \"shop/buy\"\nkind = \"button\"\non = \"buy\"\n\n";
    assert_eq!(t, TEXT.replace("# The way out", &format!("{new}# The way out")));
    let t = after(&[add("shop/note", Kind::Text, None)]);
    assert_eq!(t, format!("{TEXT}\n[[block]]\nname = \"shop/note\"\nkind = \"text\"\ntext = \"new\"\n"));

    let t = after(&[Change::Remove { block: "shop/head".into() }]);
    assert_eq!(names(&t), ["shop", "shop/leave"]);
    assert!(!t.contains("Its head") && t.contains("# The way out"), "{t}");

    let t = after(&[Change::Order { block: "shop/leave".into(), after: None }]);
    assert_eq!(names(&t), ["shop", "shop/leave", "shop/head", "shop/head/title"]);
    assert!(t.contains("# The way out\n[[block]]\nname = \"shop/leave\""), "{t}");
    let back = Change::Order { block: "shop/leave".into(), after: Some("shop/head".into()) };
    assert_eq!(change(FILE, &t, &[back]).unwrap(), TEXT);
}
#[test]
fn a_new_name_takes_the_blocks_inside_along() {
    let to = |block: &str, to: &str| Change::Rename { block: block.into(), to: to.into() };
    let t = after(&[to("shop/head", "shop/top")]);
    assert_eq!(t, TEXT.replace("shop/head", "shop/top"));
    let t = after(&[to("shop/leave", "shop/head/leave")]);
    assert_eq!(names(&t), ["shop", "shop/head", "shop/head/title", "shop/head/leave"]);
    refused(to("shop/leave", "shop/head"), "already a block 'shop/head'");
}
#[test]
fn a_copy_stands_behind_its_model_with_everything_in_it() {
    let copy = |block: &str, to: &str| Change::Copy { block: block.into(), to: to.into() };
    let t = after(&[copy("shop/head", "shop/head_2"), set("shop/head_2/title", "text", "More")]);
    let all = ["shop", "shop/head", "shop/head/title", "shop/head_2", "shop/head_2/title", "shop/leave"];
    assert_eq!(names(&t), all);
    assert!(t.contains("text = \"Shop\"  # short") && t.contains("text = \"More\"  # short"), "{t}");
    let t = after(&[copy("shop/leave", "shop/head/leave")]);
    assert_eq!(names(&t), ["shop", "shop/head", "shop/head/title", "shop/head/leave", "shop/leave"]);
    refused(copy("shop/leave", "shop/head"), "already a block 'shop/head'");
    refused(copy("shop/leave", "shop/door/leave"), "there is no block 'shop/door'");
    refused(Change::Rename { block: "shop/head".into(), to: "shop/head/title/x".into() }, "in itself");
}
#[test]
fn sample_values_are_written_into_the_preview() {
    let put = |key: &str, value: Option<Value>| Change::Preview { key: key.into(), value };
    let t = after(&[put("coins", Some(5.into()))]);
    assert_eq!(t, format!("{TEXT}\n[preview]\ncoins = 5\n"));
    let more = change(FILE, &t, &[put("coins", Some(7.into())), put("poor", Some(true.into()))]).unwrap();
    assert_eq!(more, t.replace("coins = 5\n", "coins = 7\npoor = true\n"));
    assert_eq!(change(FILE, &more, &[put("poor", None)]).unwrap(), t.replace("coins = 5", "coins = 7"));
    let chest = &CASES[3];
    let rows: Value = "v = [{ id = \"ink\", title = \"Ink\", count = 2, many = true, locked = false }]"
        .parse::<toml::Table>()
        .unwrap()["v"]
        .clone();
    let new = change(chest.name, chest.toml, &[put("things", Some(rows))]).unwrap();
    let read = read(chest.name, &new).unwrap_or_else(|e| panic!("{e}\n{new}"));
    assert_eq!(read.preview.unwrap()["things"].as_array().unwrap().len(), 1, "{new}");
}
#[test]
fn a_change_that_breaks_the_file_is_refused() {
    refused(set("shop", "w", "wide"), "line 10: w of 'shop' has to be a number");
    refused(set("shop/door", "w", 3), "there is no block 'shop/door'");
    refused(set("shop", "name", "x"), "rename");
    refused(Change::Order { block: "shop/leave".into(), after: Some("shop/head/title".into()) }, "the same block");
    refused(Change::Add { block: "door".into(), kind: Kind::Row, after: None }, "one outermost block");
}
#[test]
fn a_screen_without_head_gets_one() {
    let bare = "[[block]]\nname = \"a\"\nkind = \"row\"\n";
    let head = Change::Screen { key: "modal".into(), value: Some(true.into()) };
    assert_eq!(change(FILE, bare, &[head]).unwrap(), format!("[screen]\nmodal = true\n\n{bare}"));
}
#[test]
fn the_history_of_a_project_takes_the_new_text() {
    let root = std::env::temp_dir().join(format!("skald_screen_edit_{}", std::process::id()));
    std::fs::create_dir_all(root.join("screens")).unwrap();
    std::fs::write(root.join("game.toml"), "title = \"t\"\n").unwrap();
    std::fs::write(root.join(FILE), TEXT).unwrap();
    let mut p = Project::new(&root);
    p.open(FILE).unwrap();
    let head = p.things(FILE)[0];
    let e = p.set(head, "dim", skald_edit::json!(0.5)).unwrap_err().to_string();
    assert!(e.starts_with("screens/shop.toml is a screen"), "{e}");
    assert!(p.unset(head, "dim").is_err());
    assert_eq!(p.text(FILE).unwrap(), TEXT);
    let new = after(&[set("shop", "w", 520)]);
    p.set_text(FILE, &new).unwrap();
    assert_eq!(p.text(FILE).unwrap(), new);
    p.undo().unwrap();
    assert_eq!(p.text(FILE).unwrap(), TEXT);
    std::fs::remove_dir_all(&root).ok();
}
