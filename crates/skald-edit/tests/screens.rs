mod support;
use serde_json::{Value, json};
use skald_edit::{
    Project,
    actions::{Answer, Args},
};
use support::Place;

const STALL: &str = r#"# The stall
[screen]
modal = true # takes the keys

[[block]]
name = "stall"
kind = "panel"
w = 460

[[block]]
name = "stall/title"
kind = "text"
text = "The stall"

# What it sells
[[block]]
name = "stall/buy"
kind = "button"
text = "Buy"
on = "buy"
first = true

[preview]
coins = 5
"#;
const SCRIPT: &str = "local U = require(\"skald/ui\")\nU.focus.set(\"stall/buy\")\n";

fn open(name: &str) -> (Place, Project) {
    let files = [("screens/stall.toml", STALL), ("scripts/shop.luau", SCRIPT)];
    let place = Place::new(name, &files);
    let p = Project::new(place.game());
    (place, p)
}
fn act(p: &mut Project, name: &str, mut args: Value) -> Answer {
    args["in"] = json!("stall");
    p.act(name, &args.clone().into()).unwrap_or_else(|e| panic!("{name} {args}: {e:#}"))
}
fn fails(p: &mut Project, name: &str, mut args: Value, says: &str) {
    args["in"] = args["in"].as_str().unwrap_or("stall").into();
    let before = p.text("screens/stall.toml");
    let error = format!("{:#}", p.act(name, &args.clone().into()).unwrap_err());
    assert!(error.contains(says), "{name} {args}: {error}");
    assert!(before.is_none() || before == p.text("screens/stall.toml"), "{name} {args}");
}
fn text(p: &Project) -> String {
    p.text("screens/stall.toml").unwrap()
}
fn names(p: &mut Project) -> Vec<String> {
    let all = act(p, "object.list", json!({})).more["blocks"].clone();
    all.as_array().unwrap().iter().map(|b| b["path"].as_str().unwrap().to_string()).collect()
}

#[test]
fn the_blocks_of_a_screen_are_addressed_like_objects() {
    let (_place, mut p) = open("screens_read");
    assert_eq!(names(&mut p), ["stall", "stall/title", "stall/buy"]);
    let all = act(&mut p, "object.list", json!({ "what": "stall/*" })).more["blocks"].clone();
    assert_eq!(
        (&all[1]["path"], &all[1]["kind"], &all[1]["on"]),
        (&json!("stall/buy"), &json!("button"), &json!("buy"))
    );
    let buy = act(&mut p, "object.get", json!({ "what": "buy" })).more["blocks"][0].clone();
    assert_eq!((&buy["values"]["text"], &buy["defaults"]["align"]), (&json!("Buy"), &json!("center")));
    let one = act(&mut p, "object.get", json!({ "what": "stall", "key": "gap" })).more["blocks"][0].clone();
    assert_eq!((&one["value"], &one["written"]), (&json!(0), &json!(false)));
    let head = act(&mut p, "object.get", json!({ "what": "/" })).more["blocks"][0].clone();
    assert_eq!((&head["values"]["modal"], &head["preview"]["coins"]), (&json!(true), &json!(5)));
    let list = p.act("screen.list", &json!({}).into()).unwrap().more["screens"].clone();
    assert_eq!(list, json!([{ "name": "stall", "file": "screens/stall.toml", "kind": "menu", "blocks": 3 }]));
    assert_eq!(text(&p), STALL);
}
#[test]
fn values_change_and_every_comment_stays() {
    let (_place, mut p) = open("screens_set");
    let answer = act(&mut p, "object.set", json!({ "what": "stall/buy", "key": "text", "value": "Buy bread" }));
    let change = &answer.changed[0];
    assert_eq!((change.object.as_str(), change.key.as_str(), &change.old), ("stall/buy", "text", &json!("Buy")));
    assert_eq!(answer.undo.as_deref(), Some("Set text of stall/buy"));
    assert_eq!(text(&p), STALL.replace("text = \"Buy\"", "text = \"Buy bread\""));
    act(&mut p, "object.set", json!({ "what": "stall", "key": "w", "value": "+40" }));
    act(&mut p, "object.set", json!({ "what": "/", "with": { "dim": 0.4, "preview.coins": 9 } }));
    act(&mut p, "object.unset", json!({ "what": "stall/buy", "key": "first" }));
    let now = text(&p);
    for part in ["w = 500", "dim = 0.4", "coins = 9", "# takes the keys", "# What it sells", "# The stall"] {
        assert!(now.contains(part), "{part}\n{now}");
    }
    assert!(!now.contains("first"), "{now}");
    let dry = act(&mut p, "object.set", json!({ "what": "stall", "key": "w", "value": 1, "dry": true }));
    assert_eq!((dry.changed.len(), text(&p)), (1, now));
    (0..4).for_each(|_| assert!(p.undo().is_some()));
    assert_eq!(text(&p), STALL);
}
#[test]
fn the_first_sample_value_brings_the_others_along() {
    let (_place, mut p) = open("screens_samples");
    act(&mut p, "object.unset", json!({ "what": "/", "key": "preview.coins" }));
    let bare = text(&p).replace("[preview]\n", "");
    p.transact("Take the samples away", |p| p.set_text("screens/stall.toml", &bare)).unwrap();
    act(&mut p, "object.set", json!({ "what": "stall/title", "key": "text", "value": "{who} has {coins}" }));
    act(&mut p, "object.set", json!({ "what": "/", "key": "preview.coins", "value": 7 }));
    let own = p.screen("screens/stall.toml").unwrap().preview.unwrap();
    assert_eq!((own["coins"].as_integer(), own["who"].as_str()), (Some(7), Some("who")));
}
#[test]
fn blocks_come_move_double_and_go() {
    let (_place, mut p) = open("screens_blocks");
    let path = |a: &Answer| a.more["path"].as_str().unwrap().to_string();
    let row = act(&mut p, "object.add", json!({ "with": { "kind": "row" }, "before": "stall/buy", "name": "foot" }));
    assert_eq!(path(&row), "stall/foot");
    assert_eq!(names(&mut p), ["stall", "stall/title", "stall/foot", "stall/buy"]);
    let moved = act(&mut p, "object.move", json!({ "what": "stall/buy", "to": "stall/foot" }));
    assert_eq!(moved.more["paths"], json!(["stall/foot/buy"]));
    assert_eq!(moved.warnings, ["scripts say \"stall/buy\" and stay as they are, look at them: scripts/shop.luau:2"]);
    let two = act(&mut p, "object.copy", json!({ "what": "stall/foot/buy", "count": 2 }));
    assert_eq!(two.more["paths"], json!(["stall/foot/buy_2", "stall/foot/buy_3"]));
    assert_eq!(text(&p).matches("first = true").count(), 1);
    act(&mut p, "object.move", json!({ "what": "stall/foot/buy_3", "before": "stall/foot/buy" }));
    act(&mut p, "object.move", json!({ "what": "stall/title", "after": "stall/foot" }));
    let now = ["stall", "stall/foot", "stall/foot/buy_3", "stall/foot/buy", "stall/foot/buy_2", "stall/title"];
    assert_eq!(names(&mut p), now);
    let new = act(&mut p, "object.rename", json!({ "what": "stall/foot", "name": "below" }));
    assert_eq!((path(&new).as_str(), names(&mut p)[2].as_str()), ("stall/below", "stall/below/buy_3"));
    act(&mut p, "object.delete", json!({ "what": ["stall/below", "stall/below/buy"] }));
    assert_eq!(names(&mut p), ["stall", "stall/title"]);
    (0..7).for_each(|_| assert!(p.undo().is_some()));
    assert_eq!(text(&p), STALL);
}
#[test]
fn a_copied_block_goes_into_another_screen_with_its_samples() {
    let (_place, mut p) = open("screens_paste");
    let (stall, bar) = ("screens/stall.toml", "screens/bar.toml");
    p.act("screen.new", &json!({ "name": "bar" }).into()).unwrap();
    p.act("object.set", &json!({ "what": "/", "with": { "preview.coins": 1 }, "in": "bar" }).into()).unwrap();
    let clip = p.copy_block(stall, "stall/buy").unwrap();
    assert!(clip.starts_with("# What it sells\n[[block]]\n") && clip.ends_with("first = true\n"), "{clip}");
    assert_eq!(p.paste_blocks(stall, Some("stall/title"), &clip).unwrap(), ["stall/buy_2"]);
    assert_eq!(names(&mut p), ["stall", "stall/title", "stall/buy_2", "stall/buy"]);
    assert_eq!(text(&p).matches("first = true").count(), 1);
    let clip = clip.replace("\"Buy\"", "\"Buy for {price}\"");
    assert_eq!(p.paste_blocks(bar, Some("bar"), &clip).unwrap(), ["bar/buy"]);
    let two = format!("{clip}\n[[block]]\nname = \"line\"\nkind = \"rule\"\n");
    assert_eq!(p.paste_blocks(bar, Some("bar/title"), &two).unwrap(), ["bar/buy_2", "bar/line"]);
    let s = p.screen(bar).unwrap();
    let all: Vec<&str> = s.blocks.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(all, ["bar", "bar/title", "bar/buy_2", "bar/line", "bar/buy"]);
    assert!(s.blocks[4].values.contains_key("first") && !s.blocks[2].values.contains_key("first"));
    let preview = s.preview.unwrap();
    assert_eq!((preview["coins"].as_integer(), preview["price"].as_str()), (Some(1), Some("price")));
    let error = p.paste_blocks(bar, None, "[[object]]\nname = \"lamp\"\n").unwrap_err().to_string();
    assert!(error.contains("nothing is copied that belongs into a screen"), "{error}");
    assert!(p.copy_block(stall, "stall/bye").is_err());
}
#[test]
fn a_block_goes_with_everything_in_it_and_all_of_that_counts() {
    let (_place, mut p) = open("screens_count");
    act(&mut p, "object.add", json!({ "with": { "kind": "row" }, "name": "foot" }));
    act(&mut p, "object.move", json!({ "what": ["stall/title", "stall/buy"], "to": "stall/foot" }));
    let gone = json!({ "what": "stall/foot", "in": "stall" }).into();
    assert_eq!(p.rehearse(&[], "object.delete", &gone).unwrap().deleted(), 3);
    assert_eq!(act(&mut p, "object.delete", json!({ "what": "stall/foot" })).deleted(), 3);
}
#[test]
fn blocks_are_put_into_a_new_one_where_the_first_of_them_stood() {
    let (_place, mut p) = open("screens_group");
    act(&mut p, "object.set", json!({ "what": "stall/title", "key": "w", "value": "50%" }));
    let both = json!({ "what": ["stall/buy", "stall/title"], "name": "foot", "kind": "row" });
    let made = act(&mut p, "object.group", both);
    assert_eq!(made.more["path"], json!("stall/foot"));
    assert_eq!(made.warnings.len(), 1);
    assert_eq!(names(&mut p), ["stall", "stall/foot", "stall/foot/title", "stall/foot/buy"]);
    let s = p.screen("screens/stall.toml").unwrap();
    let wide = |i: usize| s.blocks[i].values.get("w").and_then(|w| w.as_str());
    assert_eq!((s.blocks[1].kind.name(), wide(1), wide(2)), ("row", Some("50%"), Some("grow")));
    assert!(text(&p).contains("# What it sells\n[[block]]\nname = \"stall/foot/buy\""));
    act(&mut p, "object.group", json!({ "what": "stall", "name": "all", "kind": "stack" }));
    act(&mut p, "object.set", json!({ "what": "all/stall", "with": { "left": 20, "top": 8 } }));
    act(&mut p, "object.group", json!({ "what": "all/stall", "name": "in" }));
    let s = p.screen("screens/stall.toml").unwrap();
    assert_eq!((s.blocks[1].name.as_str(), s.blocks[1].kind.name()), ("all/in", "column"));
    assert!(s.blocks[1].values.contains_key("left") && !s.blocks[2].values.contains_key("left"));
    fails(&mut p, "object.group", json!({ "what": "buy", "name": "x", "kind": "button" }), "not into 'button'");
    fails(&mut p, "object.group", json!({ "what": ["buy", "in"], "name": "in" }), "already a block 'all/in'");
    fails(&mut p, "object.group", json!({ "what": "buy", "name": "a/b" }), "a name has no '/'");
    (0..5).for_each(|_| assert!(p.undo().is_some()));
    assert_eq!(text(&p), STALL);
}
#[test]
fn a_free_block_is_one_step_and_takes_its_place_along() {
    let (_place, mut p) = open("screens_free");
    let free = json!({ "anchor": "top left", "x": 40, "y": 30.5, "room": [120, 40] });
    act(&mut p, "object.set", json!({ "what": "stall/buy", "with": free }));
    let now = text(&p);
    for part in ["anchor = \"top left\"", "y = 30.5", "room = [120, 40]", "# What it sells", "# The stall"] {
        assert!(now.contains(part), "{part}\n{now}");
    }
    let none = json!({ "anchor": null, "x": null, "y": null, "room": null });
    act(&mut p, "object.set", json!({ "what": "stall/buy", "with": none }));
    assert_eq!(text(&p), STALL);
    p.undo().unwrap();
    assert_eq!(text(&p), now);
    act(&mut p, "object.copy", json!({ "what": "stall/buy" }));
    let of = |p: &Project, name: &str| {
        let s = p.screen("screens/stall.toml").unwrap();
        let b = &s.blocks[s.find(name).unwrap()];
        ["anchor", "x", "y", "room"].map(|k| b.values.get(k).map(|v| v.to_string()).unwrap_or_default())
    };
    assert_eq!(of(&p, "stall/buy_2"), ["\"top left\"", "64", "54.5", ""]);
    p.undo().unwrap();
    act(&mut p, "object.group", json!({ "what": "stall/buy", "name": "box" }));
    assert_eq!(of(&p, "stall/box"), ["\"top left\"", "40", "30.5", "[120, 40]"]);
    assert_eq!(of(&p, "stall/box/buy"), ["", "", "", ""]);
    (0..2).for_each(|_| assert!(p.undo().is_some()));
    assert_eq!(text(&p), STALL);
}
#[test]
fn an_entry_of_a_list_is_changed_by_its_number() {
    let (_place, mut p) = open("screens_entries");
    let list = json!({ "with": { "kind": "list", "each": "goods" }, "parent": "stall", "name": "all" });
    act(&mut p, "object.add", list);
    let set =
        json!({ "what": "/", "with": { "preview.goods.1.title": "Rope", "preview.goods.3": { "title": "Key" } } });
    act(&mut p, "object.set", set);
    act(&mut p, "object.unset", json!({ "what": "/", "key": "preview.goods.0" }));
    let goods = p.screen("screens/stall.toml").unwrap().preview.unwrap()["goods"].as_array().unwrap().clone();
    let titles: Vec<&str> = goods.iter().filter_map(|g| g["title"].as_str()).collect();
    assert_eq!(titles, ["Rope", "Third", "Key"]);
}
#[test]
fn every_kind_can_be_added_and_is_read_again() {
    let (_place, mut p) = open("screens_kinds");
    for kind in skald_screen::Kind::ALL {
        let answer = act(&mut p, "object.add", json!({ "with": { "kind": kind.name() } }));
        assert_eq!(answer.more["path"], json!(format!("stall/{kind}")), "{kind}");
    }
    let s = p.screen("screens/stall.toml").unwrap();
    assert!(s.find("stall/list/entry").is_some() && s.preview.unwrap()["entries"].as_array().unwrap().len() == 3);
}
#[test]
fn a_new_screen_begins_with_something_to_look_at() {
    let (_place, mut p) = open("screens_new");
    let new = |p: &mut Project, args: Value| p.act("screen.new", &args.into()).map_err(|e| format!("{e:#}"));
    assert_eq!(new(&mut p, json!({ "name": "shop/till" })).unwrap().more["file"], "screens/shop/till.toml");
    assert!(p.text("screens/shop/till.toml").unwrap().contains("name = \"till/title\""));
    new(&mut p, json!({ "name": "second", "like": "stall" })).unwrap();
    assert_eq!(p.text("screens/second.toml").unwrap(), STALL);
    assert_eq!(p.screens(), ["screens/second.toml", "screens/shop/till.toml", "screens/stall.toml"]);
    for (like, ..) in skald_edit::actions::READY {
        let file = new(&mut p, json!({ "name": format!("own_{like}"), "like": like })).unwrap().more["file"].clone();
        let text = p.text(file.as_str().unwrap()).unwrap();
        assert!(text.contains(&format!("name = \"own_{like}\"")) && !text.contains("NAME"), "{text}");
        let script = p.act("screen.script", &json!({ "name": format!("own_{like}") }).into()).unwrap();
        assert!(script.more["script"].as_str().unwrap().contains(&format!("U.screen(\"own_{like}\"")), "{like}");
    }
    assert!(
        new(&mut p, json!({ "name": "x", "like": "men" }))
            .unwrap_err()
            .contains("--like takes empty, menu, pause, won, lost, counter")
    );
    assert!(new(&mut p, json!({ "name": "stall" })).unwrap_err().contains("already exists"));
    assert!(new(&mut p, json!({ "name": "../out" })).unwrap_err().contains("is no name"));
}
#[test]
fn what_a_screen_cannot_do_is_refused_and_changes_nothing() {
    let (_place, mut p) = open("screens_wrong");
    let p = &mut p;
    fails(p, "object.get", json!({ "what": "stall/bye" }), "did you mean 'stall/buy'?");
    fails(p, "object.list", json!({ "in": "stal" }), "did you mean 'stall'?");
    fails(p, "object.set", json!({ "what": "stall/buy", "key": "widht", "value": 3 }), "no key 'widht'");
    fails(p, "object.set", json!({ "what": "stall/buy", "key": "text" }), "text needs a value");
    fails(p, "object.add", json!({}), "say what it is with kind=button");
    fails(p, "object.add", json!({ "with": { "kind": "buton" } }), "there is no kind 'buton'");
    fails(p, "object.add", json!({ "with": { "kind": "text" }, "prefab": "lamp" }), "'prefab' belongs to a scene");
    fails(p, "object.move", json!({ "what": "stall/buy", "to": "stall/title" }), "is a text and cannot hold");
    fails(p, "object.move", json!({ "what": "stall/buy" }), "say where to");
    fails(p, "object.move", json!({ "what": "stall", "to": "stall/buy" }), "in itself");
    fails(p, "object.delete", json!({ "what": "stall" }), "holds everything in this screen");
    fails(p, "object.rename", json!({ "what": "stall/buy", "name": "title" }), "already a block");
}
#[test]
fn a_change_of_a_menu_can_be_rehearsed_and_wait_for_a_yes() {
    let (_place, mut p) = open("screens_rehearse");
    let gone = |what: &str| -> Args { json!({ "what": what, "in": "stall" }).into() };
    let add = json!({ "in": "stall", "with": { "kind": "rule" } });
    let before = [("object.add".to_string(), Args::from(add))];
    p.rehearse(&before, "object.delete", &gone("stall/rule")).unwrap();
    p.rehearse(&[], "object.delete", &gone("stall/buy")).unwrap();
    assert_eq!(text(&p), STALL);
    let error = p.rehearse(&[], "object.delete", &gone("stall/bay")).unwrap_err().to_string();
    assert!(error.contains("did you mean 'stall/buy'"), "{error}");
    p.act_without("object.delete", &gone("stall/buy"), &[]).unwrap();
    assert!(!text(&p).contains("stall/buy"));
}
