use super::*;
use glam::Vec3;

fn states(name: &str, land: &str) -> States {
    let dir = std::env::temp_dir().join(format!("skald_states_{name}_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    States { dir, first: format!("land_{land}"), longer: vec![] }
}
fn make(s: &States, names: &[&str]) -> Used {
    let _gate = s.enter().unwrap();
    let part = |n: &&str| Part { model: format!("{}_{n}", s.first), at: Vec3::ZERO, solid: false, hidden: false };
    let parts: Vec<Part> = names.iter().map(part).collect();
    for p in &parts {
        fs::write(s.dir.join(format!("{}.skm", p.model)), b"x").unwrap();
    }
    let used = s.keep(&parts).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    used
}
fn age(s: &States, file: &str, days: u64) {
    let f = open(&s.dir.join(file)).unwrap();
    f.set_modified(SystemTime::now() - Duration::from_secs(days * 24 * 3600)).unwrap();
}
fn there(s: &States, file: &str) -> bool {
    s.dir.join(file).is_file()
}

#[test]
fn older_states_go_and_what_somebody_uses_stays() {
    let s = states("older", "a");
    let used = make(&s, &["first", "both"]);
    for n in ["second", "third", "fourth"] {
        drop(make(&s, &[n, "both"]));
    }
    assert_eq!(s.tidy(), Some(1));
    assert!(there(&s, "land_a_first.skm") && !there(&s, "land_a_second.skm"));
    assert!(["third", "fourth", "both"].iter().all(|n| there(&s, &format!("land_a_{n}.skm"))));
    drop(used);
    assert_eq!(s.tidy(), Some(1));
    assert!(!there(&s, "land_a_first.skm") && there(&s, "land_a_both.skm"));
    assert_eq!((s.lists().unwrap().stay.len(), s.tidy()), (LAST, Some(0)));
    fs::remove_dir_all(&s.dir).unwrap();
}
#[test]
fn who_goes_back_to_a_state_finds_it() {
    let s = states("back", "a");
    for n in ["one", "two", "one", "two", "one", "three"] {
        drop(make(&s, &[n]));
        s.tidy();
    }
    assert!(!there(&s, "land_a_two.skm") && there(&s, "land_a_one.skm") && there(&s, "land_a_three.skm"));
    fs::remove_dir_all(&s.dir).unwrap();
}
#[test]
fn the_next_program_goes_on_where_one_ended_while_removing() {
    let s = states("ended", "a");
    for n in ["one", "two", "three"] {
        drop(make(&s, &[&format!("{n}_a"), &format!("{n}_b")]));
    }
    let old = s.old().unwrap().0;
    assert_eq!((old.len(), s.remove(&old[..1])), (2, Some(1)));
    assert_eq!(s.lists().unwrap().dead.len(), 1);
    assert_eq!(s.tidy(), Some(1));
    assert!(old.iter().all(|p| !p.exists()) && s.lists().unwrap().dead.is_empty());
    fs::remove_dir_all(&s.dir).unwrap();
}
#[test]
fn several_remove_at_once_and_nothing_is_left() {
    let s = states("several", "a");
    for round in 0..20 {
        for n in 0..6 {
            let _gate = s.enter().unwrap();
            let model = format!("land_a_{round}_{n}");
            fs::write(s.dir.join(format!("{model}.skm")), b"x").unwrap();
            drop(s.keep(&[Part { model, at: Vec3::ZERO, solid: false, hidden: false }]).unwrap());
        }
        let all: Vec<_> = (0..6).map(|_| s.clone()).map(|s| std::thread::spawn(move || s.tidy())).collect();
        assert!(all.into_iter().all(|t| t.join().unwrap().is_some()), "round {round}");
        let l = s.lists().unwrap();
        assert_eq!((l.stay.len(), l.dead.len()), (LAST, 0), "round {round}");
    }
    assert_eq!(fs::read_dir(&s.dir).unwrap().flatten().filter(|f| is_piece(&f.path())).count(), LAST);
    fs::remove_dir_all(&s.dir).unwrap();
}
#[test]
fn only_pieces_of_this_land_go() {
    let (mut s, other) = (states("own", "a"), states("own", "a_b"));
    drop(make(&other, &["road"]));
    drop(make(&s, &["road"]));
    for f in ["land_a_left.skm", "land_a_left.key", "land_a_new.skm", "land_a_c_road.skm", "chair.skm", "land_a_x.nav"]
    {
        fs::write(s.dir.join(f), b"x").unwrap();
    }
    for f in ["land_a_left.skm", "land_a_left.key", "land_a_c_road.skm", "land_a_b_road.skm", "chair.skm"] {
        age(&s, f, 3);
    }
    age(&s, "land_a_road.skm", 3);
    age(&s, "land_a_x.nav", 3);
    s.longer = vec!["land_a_c_".into()];
    assert_eq!(s.tidy(), Some(2));
    assert!(!there(&s, "land_a_left.skm") && !there(&s, "land_a_left.key"));
    for f in ["a_road.skm", "a_new.skm", "a_c_road.skm", "a_b_road.skm", "a_x.nav"] {
        assert!(there(&s, &format!("land_{f}")), "{f}");
    }
    assert!(there(&s, "chair.skm"));
    fs::remove_dir_all(&s.dir).unwrap();
}
#[test]
fn nothing_goes_while_somebody_writes() {
    let s = states("writes", "a");
    for n in ["one", "two", "three"] {
        drop(make(&s, &[n]));
    }
    let gate = s.enter().unwrap();
    let waits = std::thread::spawn({
        let s = s.clone();
        move || s.tidy()
    });
    std::thread::sleep(Duration::from_millis(200));
    assert!(!waits.is_finished() && there(&s, "land_a_one.skm"));
    drop(gate);
    assert_eq!(waits.join().unwrap(), Some(1));
    assert!(!there(&s, "land_a_one.skm"));
    fs::remove_dir_all(&s.dir).unwrap();
}
