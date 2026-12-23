//! Was im Handbuch und in `skald new` steht, läuft auch: jede ganze Datei `sims/…` aus docs/en/simulation.md und die
//! Wiese der Vorlage `wildlife`.
use skald_sim::{Ask, Flat, Sim, SimDesc};

const BOOK: &str = include_str!("../../../docs/en/simulation.md");
const MEADOW: &str = include_str!("../../skald-start/games/wildlife/sims/wildlife.toml");

fn sim(name: &str, text: &str, seed: u64) -> Sim {
    let d = SimDesc::read(&[(format!("{name}.toml"), text.into())], &[]).unwrap_or_else(|e| panic!("{name}: {e:#}"));
    Sim::new(d, &Flat, seed).unwrap_or_else(|e| panic!("{name}: {e:#}"))
}
/// Name und Text jedes Beispiels, das mit `# sims/<name>.toml` anfängt
fn examples() -> Vec<(String, String)> {
    let book = BOOK.replace("\r\n", "\n");
    let blocks = book.split("```toml\n").skip(1).filter_map(|b| b.split("```").next());
    let one = |b: &str| Some((b.strip_prefix("# sims/")?.split(".toml").next()?.to_string(), b.to_string()));
    blocks.filter_map(one).collect()
}
fn example(name: &str, seed: u64) -> Sim {
    let all = examples();
    let (_, text) = all.iter().find(|e| e.0 == name).unwrap_or_else(|| panic!("the handbook has no sims/{name}.toml"));
    sim(name, text, seed)
}
fn count(s: &Sim, kind: &str) -> usize {
    s.stage.tables[s.table(kind).unwrap()].count()
}
fn seconds(s: &mut Sim, n: f32) {
    (0..(n / s.stage.tick) as u32).for_each(|_| s.step());
}

#[test]
fn every_example_of_the_handbook_runs() {
    let all = examples();
    assert!(all.len() >= 4, "only {} examples found", all.len());
    for (name, text) in all {
        let mut s = sim(&name, &text, 1);
        seconds(&mut s, 20.0);
        assert!(s.town.is_some() || !s.kinds.is_empty(), "{name} has nobody in it");
        assert!(s.kinds.iter().all(|k| s.stage.tables[k.table].count() > 0), "{name}");
    }
}
/// Die erste Simulation des Handbuchs stirbt weder aus, noch wächst sie über die Wiese hinaus
#[test]
fn rabbits_fill_the_meadow() {
    let mut s = example("meadow", 3);
    seconds(&mut s, 1500.0);
    let n = count(&s, "rabbit");
    println!("{n} rabbits");
    assert!((200..5000).contains(&n), "{n}");
}
#[test]
fn a_village_feeds_itself() {
    let mut s = example("hamlet", 1);
    seconds(&mut s, 5.0 * 1200.0);
    let food = s.series.last("need.food").unwrap();
    println!("{} people, food {food}", count(&s, "people"));
    assert!(count(&s, "people") > 15 && food > 0.3, "{} people, food {food}", count(&s, "people"));
}
#[test]
fn a_flu_comes_and_goes() {
    let mut s = example("flu", 4);
    seconds(&mut s, 300.0);
    let most = s.series.get("sick").unwrap().iter().copied().fold(0.0, f32::max);
    let a = Ask::read(&s.stage, "count(person, state == immune)").unwrap();
    let immune = s.stage.ask(&a);
    println!("at most {most} sick at once, {immune} immune");
    assert!(most > 25.0 && immune > 100.0 && count(&s, "person") == 400, "{most} {immune}");
}
#[test]
fn a_flock_stays_together() {
    let mut s = example("flock", 2);
    seconds(&mut s, 60.0);
    let a = Ask::read(&s.stage, "share(starling, x * x + z * z < 22500)").unwrap();
    let near = s.stage.ask(&a);
    assert!(near > 0.9, "only {near} are within 150 m");
}
#[test]
fn a_hall_empties() {
    let mut s = example("hall", 2);
    seconds(&mut s, 240.0);
    assert!(count(&s, "guest") < 300 && s.events.iter().any(|e| e.name == "out"), "{} are left", count(&s, "guest"));
}
/// Solange die Vorlage dauert, sterben ohne Hilfe weder Hasen noch Füchse aus
#[test]
fn both_kinds_live_on_the_meadow() {
    for seed in 1..=4 {
        let mut s = sim("wildlife", MEADOW, seed);
        seconds(&mut s, 300.0);
        let (hares, foxes) = (count(&s, "hare"), count(&s, "fox"));
        println!("seed {seed}: {hares} hares, {foxes} foxes");
        assert!(hares > 20 && foxes > 1, "seed {seed}: {hares} hares, {foxes} foxes");
    }
}
