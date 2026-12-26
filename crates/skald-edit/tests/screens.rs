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
    assert!(new(&mut p, json!({ "name": "x", "like": "men" })).unwrap_err().contains("--like takes empty, menu"));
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
