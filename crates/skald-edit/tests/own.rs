mod support;

use skald_edit::{
    Item, Left, Over, Project, Turned, Value,
    actions::{Args, Author},
    json,
};
use support::Place;

const FILE: &str = "scenes/s.toml";
const LAMP: &str = "[[object]]\nname = \"lamp\"\npos = [0, 1, 0]     # above the door\nlight.power = 6\n\n";
const BENCH: &str = "[[object]]\nname = \"bench\"\npos = [4, 0, 0]\n";

fn open(name: &str) -> (Place, Project) {
    let place = Place::new(name, &[("game.toml", "title = \"t\"\nstart = \"s\"\n"), (FILE, &format!("{LAMP}{BENCH}"))]);
    let mut p = Project::new(place.game());
    p.open_scene("s").unwrap();
    (place, p)
}
fn claude() -> Author {
    Author::agent("Claude")
}
fn act(p: &mut Project, by: &Author, name: &str, with: Value) {
    let mut args = Args::from(with);
    args.0.insert("scene".into(), json!("s"));
    p.signed(by, |p| p.act(name, &args)).unwrap();
}
fn set(p: &mut Project, by: &Author, what: &str, key: &str, value: Value) {
    act(p, by, "object.set", json!({"what": what, "key": key, "value": value}));
}
fn get(p: &Project, what: &str, key: &str) -> Option<Value> {
    let all = p.objects(FILE).unwrap();
    p.get(p.object_item(&all, all.at(what)?)?, key)
}
fn has(p: &Project, what: &str) -> bool {
    p.objects(FILE).unwrap().at(what).is_some()
}
fn text(p: &Project) -> String {
    p.text(FILE).unwrap()
}
fn done(turned: anyhow::Result<Turned>) -> Vec<String> {
    match turned.unwrap() {
        Turned::Done { left, .. } => left.iter().map(Left::what).collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_last_own_step_goes_back_and_the_agents_stay() {
    let (_place, mut p) = open("own_last");
    let me = Author::human();
    set(&mut p, &me, "lamp", "pos", json!([1, 1, 0]));
    set(&mut p, &me, "lamp", "light.power", json!(7));
    set(&mut p, &claude(), "lamp", "light.range", json!(12));
    set(&mut p, &claude(), "bench", "pos", json!([5, 0, 0]));
    let before = text(&p);
    assert!(done(p.undo_of(&me, Over::Ask)).is_empty());
    assert!(done(p.undo_of(&me, Over::Ask)).is_empty());
    assert_eq!((get(&p, "lamp", "pos"), get(&p, "lamp", "light.power")), (Some(json!([0, 1, 0])), Some(json!(6))));
    assert_eq!((get(&p, "lamp", "light.range"), get(&p, "bench", "pos")), (Some(json!(12)), Some(json!([5, 0, 0]))));
    assert!(text(&p).contains("# above the door"));
    assert_eq!(p.undo_of(&me, Over::Ask).unwrap(), Turned::Nothing);
    assert_eq!(p.authors(), [claude(), claude(), me.clone(), me.clone()]);

    assert!(done(p.signed(&claude(), |p| p.undo_of(&claude(), Over::Ask))).is_empty());
    assert_eq!(get(&p, "bench", "pos"), Some(json!([4, 0, 0])));
    (0..2).for_each(|_| assert!(done(p.redo_of(&me)).is_empty()));
    assert_eq!(p.redo_of(&me).unwrap(), Turned::Nothing);
    assert!(done(p.redo_of(&claude())).is_empty());
    assert_eq!(text(&p), before);
}
#[test]
fn a_value_somebody_else_changed_since_is_asked_about() {
    let (_place, mut p) = open("own_clash");
    let me = Author::human();
    set(&mut p, &me, "lamp", "light.power", json!(7));
    set(&mut p, &claude(), "lamp", "light.power", json!(9));
    let before = text(&p);
    let Turned::Clash { left, .. } = p.undo_of(&me, Over::Ask).unwrap() else { panic!() };
    assert_eq!((left.len(), left[0].what(), &left[0].by), (1, "light.power of lamp".to_string(), &claude()));
    assert_eq!((text(&p), p.steps().1), (before.clone(), 2));
    assert_eq!(done(p.undo_of(&me, Over::Take)), ["light.power of lamp"]);
    assert_eq!(get(&p, "lamp", "light.power"), Some(json!(6)));
    done(p.redo_of(&me));
    assert_eq!(text(&p), before);

    set(&mut p, &claude(), "lamp", "light.power", json!(11));
    set(&mut p, &me, "lamp", "light.power", json!(12));
    let mut undo = |with: Value| p.signed(&claude(), |p| p.act("edit.undo", &Args::from(with)));
    let error = undo(json!({})).unwrap_err().to_string();
    assert!(error.starts_with("the human changed light.power of lamp since") && error.contains("--over"), "{error}");
    assert_eq!(undo(json!({"over": true})).unwrap().more["text"].as_array().unwrap().len(), 1);
    assert_eq!(get(&p, "lamp", "light.power"), Some(json!(9)));
}
#[test]
fn objects_come_and_go_among_the_steps_of_others() {
    let (_place, mut p) = open("own_objects");
    let me = Author::human();
    act(&mut p, &me, "object.delete", json!({"what": "bench"}));
    act(&mut p, &me, "object.add", json!({"name": "car"}));
    set(&mut p, &claude(), "lamp", "pos", json!([9, 9, 9]));
    done(p.undo_of(&me, Over::Ask));
    assert!(!has(&p, "car") && !has(&p, "bench"));
    done(p.undo_of(&me, Over::Ask));
    assert!(has(&p, "bench") && get(&p, "lamp", "pos") == Some(json!([9, 9, 9])));
    (0..2).for_each(|_| drop(done(p.redo_of(&me))));
    assert!(has(&p, "car") && !has(&p, "bench"));

    act(&mut p, &claude(), "object.add", json!({"name": "flag", "parent": "car"}));
    let before = text(&p);
    let error = p.undo_of(&me, Over::Ask).unwrap_err().to_string();
    assert!(error.contains("cannot be taken back alone"), "{error}");
    assert_eq!(text(&p), before);
}
#[test]
fn what_can_be_done_again_outlives_the_steps_of_others() {
    let (place, mut p) = open("own_again");
    let me = Author::human();
    set(&mut p, &me, "lamp", "light.power", json!(7));
    set(&mut p, &me, "lamp", "pos", json!([1, 1, 0]));
    (0..2).for_each(|_| drop(done(p.undo_of(&me, Over::Ask))));
    set(&mut p, &claude(), "lamp", "pos", json!([3, 3, 3]));
    p.save().unwrap();
    place.write(FILE, &place.read(FILE).replace("[4, 0, 0]", "[4, 0, 1]"));
    p.refresh().unwrap();
    assert!(done(p.redo_of(&me)).is_empty());
    assert_eq!(done(p.redo_of(&me)), ["pos of lamp"]);
    assert_eq!((get(&p, "lamp", "light.power"), get(&p, "lamp", "pos")), (Some(json!(7)), Some(json!([3, 3, 3]))));
    assert_eq!(get(&p, "bench", "pos"), Some(json!([4, 0, 1])));
    done(p.undo_of(&me, Over::Ask));
    set(&mut p, &me, "bench", "pos", json!([0, 0, 0]));
    assert_eq!(p.redo_of(&me).unwrap(), Turned::Nothing);
}

#[derive(Clone, Debug)]
struct Step {
    mine: bool,
    slot: usize,
    old: i64,
    new: i64,
}
struct Dice(u64);
impl Dice {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}
fn expected(steps: &[Step], at: usize) -> bool {
    let x = &steps[at];
    let next = steps[at + 1..].iter().find(|y| y.slot == x.slot && y.old != y.new);
    x.old != x.new && next.is_some_and(|y| y.new != x.old)
}

#[test]
fn two_at_once_lose_nothing_in_a_thousand_rounds() {
    const KEYS: [&str; 3] = ["light.power", "light.range", "light.radius"];
    let objects =
        |i: usize| format!("[[object]]\nname = \"o{i}\"\nlight.power = 0\nlight.range = 0\nlight.radius = 0\n\n");
    let place = Place::new("own_rounds", &[(FILE, &(0..4).map(objects).collect::<String>())]);
    let mut p = Project::new(place.game());
    p.open_scene("s").unwrap();
    let all = p.objects(FILE).unwrap();
    let items: Vec<Item> = (0..4).map(|i| p.object_item(&all, all.at(&format!("o{i}")).unwrap()).unwrap()).collect();
    let (mut now, mut steps, mut dice) = ([0i64; 12], Vec::<Step>::new(), Dice(7));
    let mut clashes = 0;
    for round in 1..=1000 {
        let mine = dice.below(2) == 0;
        let by = if mine { Author::human() } else { claude() };
        let slot = dice.below(12) as usize;
        if dice.below(3) > 0 {
            let key = KEYS[slot % 3];
            p.signed(&by, |p| p.transact("Set", |p| p.set(items[slot / 3], key, json!(round)))).unwrap();
            steps.push(Step { mine, slot, old: now[slot], new: round });
            now[slot] = round;
        } else if let Some(at) = steps.iter().rposition(|s| s.mine == mine) {
            let clash = expected(&steps, at);
            let mut told = p.undo_of(&by, Over::Ask).unwrap();
            assert_eq!(matches!(told, Turned::Clash { .. }), clash, "round {round}: {told:?}\n{:?}", steps[at]);
            let over = if dice.below(2) == 0 { Over::Take } else { Over::Leave };
            if clash {
                clashes += 1;
                told = p.undo_of(&by, over).unwrap();
            }
            assert!(matches!(&told, Turned::Done { left, .. } if left.is_empty() != clash), "round {round}: {told:?}");
            let x = steps.remove(at);
            let later = steps[at..].iter_mut().filter(|y| y.slot == x.slot && x.old != x.new);
            if clash && over == Over::Take {
                later.for_each(|y| (y.old, y.new) = (x.old, x.old));
                now[x.slot] = x.old;
            } else if let Some(y) = later.into_iter().find(|y| y.old != y.new) {
                y.old = x.old;
            } else if x.old != x.new {
                now[x.slot] = x.old;
            }
        }
        for (slot, value) in now.iter().enumerate() {
            let is = p.get(items[slot / 3], KEYS[slot % 3]);
            assert_eq!(is, Some(json!(value)), "round {round}: o{} {}", slot / 3, KEYS[slot % 3]);
        }
    }
    assert!(clashes > 50, "{clashes}");
    p.save().unwrap();
    let mut again = Project::new(place.game());
    again.open_scene("s").unwrap();
    assert_eq!(text(&again), text(&p));
}
