mod support;

use skald_edit::{
    Item, Project,
    actions::{Author, Who},
    json,
};
use support::Place;

const FILE: &str = "scenes/s.toml";
const LAMP: &str = "[[object]]\nname = \"lamp\"\npos = [0, 1, 0]     # above the door\nlight.power = 6\n";

fn open(name: &str) -> (Place, Project, Item) {
    let place = Place::new(name, &[(FILE, LAMP)]);
    let mut p = Project::new(place.game());
    p.open_scene("s").unwrap();
    let lamp = p.find("s", "lamp").unwrap().into();
    (place, p, lamp)
}

#[test]
fn every_step_has_an_author() {
    let (place, mut p, lamp) = open("authors_steps");
    let claude = Author::agent("Claude").within("Warmer lamps");
    p.transact("Mine", |p| p.set(lamp, "light.power", json!(7))).unwrap();
    p.signed(&claude, |p| p.transact("Theirs", |p| p.set(lamp, "light.power", json!(9)))).unwrap();
    p.save().unwrap();
    place.write(FILE, &place.read(FILE).replace("9", "10"));
    p.refresh().unwrap();
    assert_eq!(p.authors(), [Author::human(), claude.clone(), Author::file()]);
    p.undo().unwrap();
    p.undo().unwrap();
    assert_eq!(p.authors(), [Author::human(), claude.clone(), Author::file()]);
    p.redo().unwrap();
    let last: Vec<Author> = p.foreign_since(0).into_iter().map(|f| f.by).collect();
    assert_eq!(last, [claude]);
    assert!(p.signed(&Author::agent("x"), |p| p.foreign_since(p.step_id())).is_empty());
}
#[test]
fn a_step_that_fails_leaves_no_author() {
    let (_place, mut p, lamp) = open("authors_fail");
    let failed: anyhow::Result<()> = p.signed(&Author::agent("Claude"), |p| {
        p.transact("Broken", |p| {
            p.set(lamp, "light.power", json!(9))?;
            anyhow::bail!("no")
        })
    });
    assert!(failed.is_err() && p.authors().is_empty());
    p.transact("Mine", |p| p.set(lamp, "light.power", json!(7))).unwrap();
    assert_eq!(p.authors()[0].kind, Who::Human);
}
#[test]
fn what_a_human_changed_in_between_is_not_the_agents() {
    let (_place, mut p, lamp) = open("authors_between");
    let claude = Author::agent("Claude");
    p.signed(&claude, |p| p.set(lamp, "light.power", json!(8))).unwrap();
    p.set(lamp, "pos", json!([0, 3, 0])).unwrap();
    p.signed(&claude, |p| p.set(lamp, "light.power", json!(9))).unwrap();
    p.signed(&claude, |p| p.set(lamp, "light.range", json!(12))).unwrap();
    let mut all = p.foreign_since(0).into_iter();
    let mut one = all.next().unwrap();
    all.for_each(|f| one.join(f));
    let keys = one.keys();
    let said =
        [("light.power".to_string(), Some(json!(6)), Some(json!(9))), ("light.range".into(), None, Some(json!(12)))];
    assert_eq!(keys, said);
    assert!(one.stands(&p));
    assert!(p.take_back(&one, None).unwrap().is_empty());
    assert_eq!((p.get(lamp, "light.power"), p.get(lamp, "light.range")), (Some(json!(6)), None));
    assert_eq!(p.get(lamp, "pos"), Some(json!([0, 3, 0])));
    assert!(!one.stands(&p));
}
