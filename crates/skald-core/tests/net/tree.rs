use super::{Assets, Member, Party, opts, run, say, world_of};
use glam::Vec3;
use skald_core::{
    scene::{EntityDesc, object::Place},
    world::{AttachTo, World},
};

const NET: &str = "players = 3\n[thing.figure]\nmatch = \"tag:player\"\n[thing.part]\nmatch = \"tag:part\"\n\
                   [thing.wagon]\nmatch = \"name:wagon\"\nrange = 12\n";
const SCRIPT: &str = "net = require(\"skald/net\")\nnet.on(\"join\", function(p)\n    \
                      p.figure = world:spawn({ character = \"man\", pos = v3(p.id * 2, 0, 4), tags = { \"player\" } })\nend)\n";
const NAMES: [&str; 6] = ["house", "room", "lamp", "car", "wheel", "crate"];

fn party(name: &str, loss: f64) -> (Assets, Party) {
    let floor = "[[entity]]\npos = [0, -0.5, 0]\ncollider = { shape = \"box\", size = [90, 0.5, 90] }\n";
    let one = |(k, n): (usize, &&str)| format!("[[entity]]\nname = \"{n}\"\npos = [{k}, 1, -4]\ntags = [\"part\"]\n");
    let body = "mass = 4\ncollider = { shape = \"box\", size = [0.3, 0.3, 0.3] }\n";
    let scene = format!("{floor}{}{body}", NAMES.iter().enumerate().map(one).collect::<String>());
    let files = [("net.toml", NET), ("scenes/s.toml", &scene[..]), ("scripts/s.luau", SCRIPT)];
    let a = world_of(name, &files);
    let mut p = Party::new(&a, &opts(2, loss, 60, false)).unwrap();
    run(&mut p, &a, 1.0);
    (a, p)
}
fn id(w: &World, name: &str) -> u32 {
    w.find(name).unwrap_or_else(|| panic!("there is no '{name}'"))
}
fn change<R>(m: &mut Member, each: impl FnOnce(&mut World) -> R) -> R {
    let mut w = m.game.world.borrow_mut();
    let out = each(&mut w);
    w.settle();
    out
}
fn hang(w: &mut World, child: &str, up: &str, pos: Vec3) {
    let (child, up) = (id(w, child), id(w, up));
    w.hang_below(child, Some(up), Place::at(pos), AttachTo::Root).unwrap();
}
fn made(w: &mut World, name: &str, tag: &str) {
    let d = EntityDesc { name: name.into(), pos: Vec3::Y, tags: vec![tag.into()], ..Default::default() };
    w.spawn(&d).unwrap();
}
type State = Vec<(String, Option<String>, bool, bool, Place)>;
fn state(m: &Member, names: &[&str]) -> State {
    let w = m.game.world.borrow();
    let one = |n: &&str| {
        let e = w.get(w.find_path(n)?)?;
        let up = w.tree.parent(e.id).map(|up| w.path_of(up).rsplit('/').next().unwrap_or_default().to_string());
        Some((n.to_string(), up, e.is_off(), e.is_drawn(), e.world_place()))
    };
    names.iter().filter_map(one).collect()
}
fn is_alike(p: &Party, names: &[&str]) -> State {
    let host = state(&p.host, names);
    for (k, g) in p.guests.iter().enumerate() {
        let guest = state(g, names);
        assert_eq!(host.len(), guest.len(), "player {}: {host:?}\n{guest:?}", k + 1);
        for (a, b) in host.iter().zip(&guest) {
            assert_eq!((&a.0, &a.1, a.2, a.3), (&b.0, &b.1, b.2, b.3), "player {}", k + 1);
            assert!(a.4.is_near(b.4, 0.02), "player {}: {a:?}\n{b:?}", k + 1);
        }
    }
    host
}
fn three_levels(w: &mut World) {
    hang(w, "room", "house", Vec3::X);
    hang(w, "lamp", "room", Vec3::Y);
    hang(w, "wheel", "car", Vec3::Z);
}

#[test]
fn a_tree_of_three_levels_is_the_same_on_all_computers() {
    let (a, mut p) = party("net_tree", 0.05);
    change(&mut p.host, three_levels);
    for k in 0..60 {
        change(&mut p.host, |w| {
            let house = id(w, "house");
            let e = w.get_mut(house).unwrap();
            (e.pos.x, e.rot) = (k as f32 * 0.05, glam::Quat::from_rotation_y(k as f32 * 0.02));
        });
        p.step(&a).unwrap();
    }
    run(&mut p, &a, 1.0);
    assert_eq!(is_alike(&p, &NAMES)[2].1.as_deref(), Some("room"));
    change(&mut p.host, |w| {
        hang(w, "lamp", "wheel", Vec3::new(0.5, 0.25, 0.0));
        w.let_go(id(w, "room"));
        w.hang_in_place(id(w, "crate"), Some(id(w, "car"))).unwrap();
        w.activate(id(w, "wheel"), false).unwrap();
    });
    run(&mut p, &a, 1.0);
    let now = is_alike(&p, &NAMES);
    assert!(now[2].1.as_deref() == Some("wheel") && now[2].2 && now[1].1.is_none());
    p.enter(&a, &opts(3, 0.05, 60, false), 2).unwrap();
    run(&mut p, &a, 1.5);
    is_alike(&p, &NAMES);
    change(&mut p.host, |w| {
        w.activate(id(w, "wheel"), true).unwrap();
        w.let_go(id(w, "lamp"));
        w.remove(id(w, "car"));
    });
    run(&mut p, &a, 1.0);
    let names: Vec<String> = is_alike(&p, &NAMES).into_iter().map(|s| s.0).collect();
    assert!(names.contains(&"lamp".into()) && !names.contains(&"wheel".into()), "{names:?}");
    assert_eq!(p.lost(), None);
}
#[test]
fn what_a_script_made_below_a_parent_hangs_there_for_everybody() {
    let (a, mut p) = party("net_tree_made", 0.05);
    change(&mut p.host, |w| {
        ["leaf", "twig", "branch"].iter().for_each(|n| made(w, n, "part"));
        hang(w, "leaf", "twig", Vec3::X);
        hang(w, "twig", "branch", Vec3::Y);
        hang(w, "branch", "house", Vec3::Z);
        ["ghost", "flag"].iter().zip(["", "part"]).for_each(|(n, t)| made(w, n, t));
        hang(w, "flag", "ghost", Vec3::X * 3.0);
    });
    let mut all = NAMES.to_vec();
    all.extend(["leaf", "twig", "branch"]);
    run(&mut p, &a, 1.0);
    assert_eq!(is_alike(&p, &all).len(), all.len());
    change(&mut p.host, |w| {
        for name in ["house", "ghost"] {
            let id = id(w, name);
            w.get_mut(id).unwrap().pos += Vec3::new(2.0, 1.0, 0.0);
        }
    });
    run(&mut p, &a, 1.0);
    is_alike(&p, &all);
    let flag = state(&p.host, &["flag"])[0].4;
    for g in &p.guests {
        let there = &state(g, &["flag"])[0];
        assert!(there.1.is_none() && there.4.is_near(flag, 0.02), "a parent nobody shares: {there:?}");
    }
}
#[test]
fn a_child_that_came_first_waits_for_its_parent() {
    let (a, mut p) = party("net_tree_first", 0.0);
    change(&mut p.host, |w| {
        made(w, "sail", "part");
        made(w, "wagon", "");
        hang(w, "sail", "wagon", Vec3::Y * 2.0);
    });
    run(&mut p, &a, 1.0);
    assert!(is_alike(&p, &["sail", "wagon"])[0].3);
    say(&mut p.host, "for _, p in net.players do p.figure.pos = v3(40, 0, 0) end");
    run(&mut p, &a, 1.5);
    change(&mut p.host, |w| {
        let wagon = id(w, "wagon");
        w.get_mut(wagon).unwrap().pos.x += 3.0;
    });
    run(&mut p, &a, 0.5);
    for g in &p.guests {
        let now = state(g, &["sail", "wagon"]);
        assert!(now.len() == 1 && !now[0].3, "{now:?}");
    }
    say(&mut p.host, "for _, p in net.players do p.figure.pos = v3(0, 0, 0) end");
    run(&mut p, &a, 1.5);
    let now = is_alike(&p, &["sail", "wagon"]);
    assert!(now.len() == 2 && now[0].3 && now[0].1.as_deref() == Some("wagon"));
}
#[test]
fn a_child_of_a_script_has_the_same_path_for_everybody() {
    let (a, mut p) = party("net_tree_path", 0.05);
    let is = |p: &Party, path: &str| {
        for m in std::iter::once(&p.host).chain(&p.guests) {
            let w = m.game.world.borrow();
            let found = w.find(path).map(|id| w.path_of(id));
            assert_eq!(found.as_deref(), Some(path));
        }
    };
    let made = "branch = world:spawn({ name = 'branch', tags = { 'part' } })\n\
                leaf = world:spawn({ name = 'leaf', parent = branch, tags = { 'part' } })";
    say(&mut p.host, made);
    run(&mut p, &a, 1.0);
    is(&p, "branch/leaf");
    say(&mut p.host, "branch.parent = world:find('house')");
    run(&mut p, &a, 1.0);
    is(&p, "house/branch/leaf");
    say(&mut p.host, "leaf.parent = nil");
    run(&mut p, &a, 1.0);
    is(&p, "leaf");
}
