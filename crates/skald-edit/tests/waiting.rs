mod support;

use skald_edit::{Project, Value, actions::Args, json};
use support::Place;

const FILE: &str = "scenes/s.toml";
const LAMP: &str = "[[object]]\nname = \"lamp\"\npos = [0, 1, 0]\nlight.power = 6\n";

fn open(name: &str) -> (Place, Project) {
    let place = Place::new(name, &[("game.toml", "title = \"t\"\nstart = \"s\"\n"), (FILE, LAMP)]);
    let mut p = Project::new(place.game());
    p.open_scene("s").unwrap();
    (place, p)
}
fn get(p: &Project, path: &str, key: &str) -> Option<Value> {
    let all = p.objects(FILE).unwrap();
    p.get(p.object_item(&all, all.at(path)?)?, key)
}

#[test]
fn a_rehearsal_builds_on_what_still_waits_and_changes_nothing() {
    let (_place, mut p) = open("waiting_rehearsal");
    let args = |v: Value| Args::from(v);
    let first = ("object.add".to_string(), args(json!({"name": "car", "scene": "s"})));
    let broken =
        ("object.set".to_string(), args(json!({"what": "bus", "key": "pos", "value": [1, 0, 0], "scene": "s"})));
    let move_it = args(json!({"what": "car", "key": "pos", "value": [2, 0, 0], "scene": "s"}));
    assert!(p.rehearse(&[], "object.set", &move_it).is_err());
    let answer = p.rehearse(&[first, broken], "object.set", &move_it).unwrap();
    assert_eq!((answer.changed.len(), answer.changed[0].key.as_str()), (1, "pos"));
    assert!(p.objects(FILE).unwrap().at("car").is_none() && !p.is_dirty() && p.step_id() == 0);
    let gone = p.rehearse(&[], "object.delete", &args(json!({"what": "lamp", "scene": "s"}))).unwrap();
    assert_eq!((gone.deleted(), answer.deleted()), (1, 0));
}
#[test]
fn the_scene_can_be_seen_as_it_would_be() {
    let (place, mut p) = open("waiting_seen");
    let a = place.assets();
    let now = |p: &mut Project| {
        p.publish(&a);
        a.unsaved.text(FILE).map(|text| text.to_string()).unwrap_or_default()
    };
    assert_eq!(now(&mut p), "");
    let set = Args::from(json!({"what": "lamp", "key": "pos", "value": [3, 1, 0], "scene": "s"}));
    let add = Args::from(json!({"name": "car", "scene": "s", "with": {"pos": [5, 0, 0]}}));
    let seen = p.seen_after(|p| {
        p.act_without("object.add", &add, &[])?;
        p.act_without("object.set", &set, &[])
    });
    assert_eq!(p.pretend(Some(seen.unwrap())).into_iter().collect::<Vec<_>>(), [FILE]);
    let after = now(&mut p);
    assert!(after.contains("pos = [3, 1, 0]") && after.contains("name = \"car\""), "{after}");
    assert!(!p.is_dirty() && p.step_id() == 0 && get(&p, "lamp", "pos") == Some(json!([0, 1, 0])));
    assert_eq!(p.pretend(None).len(), 1);
    assert_eq!((now(&mut p), p.pretend(None).len()), (String::new(), 0));
    assert!(p.seen_after(|p| p.act("object.set", &json!({"what": "bus"}).into())).is_err());
}
#[test]
fn a_value_that_was_left_out_stays_as_it_is() {
    let (_place, mut p) = open("waiting_leave");
    let with = json!({"pos": [3, 0, 0], "light.power": 9, "light.range": 12});
    let args = Args::from(json!({"what": "lamp", "with": with, "scene": "s"}));
    let leave = ["light.power", "light.range"].map(|key| ("lamp".to_string(), key.to_string()));
    let answer = p.act_without("object.set", &args, &leave).unwrap();
    let keys: Vec<&str> = answer.changed.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["pos"]);
    assert_eq!((get(&p, "lamp", "light.power"), get(&p, "lamp", "light.range")), (Some(json!(6)), None));
    assert_eq!((get(&p, "lamp", "pos"), p.authors().len()), (Some(json!([3, 0, 0])), 1));
}
