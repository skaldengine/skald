//! Physik im fertigen Spiel: fallen, brechen, ziehen, zerreißen. Ohne Grafikkarte.
mod band;
mod bau;
mod fahrt;
mod gelenke;
mod gleich;
mod hilfe;
mod menge;
mod off;
mod spare;
mod steady;
mod still;
mod stuecke;
mod tree;
mod waffe;
mod wege;
mod zeit;
mod zurueck;
use hilfe::Yard;

const HELD: &str = "[[entity]]\nname = \"held\"\ncharacter = \"mensch\"\n";

#[test]
fn a_man_falls_lies_and_gets_up_again() {
    let mut y = Yard::new("fall", HELD);
    y.run(0.3);
    y.eval("go(function() wait(0.01) held:fall{ vel = v3(0, 1, 3) } end)");
    y.run(0.1);
    assert_eq!(y.eval("return held.down"), "true");
    y.run(3.0);
    let head = y.num("held:bone('head').y");
    assert!(head < 0.45, "the head is still at {head} m");
    let (hips, foot) = (y.num("held:bone('hips').y"), y.num("held:bone('foot_l').y"));
    assert!((0.02..0.4).contains(&hips) && (-0.05..0.5).contains(&foot), "hips {hips}, foot {foot}");
    // Glieder bleiben so lang, wie sie sind
    let shin = y.num("vector.magnitude(held:bone('shin_l') - held:bone('foot_l'))");
    assert!((shin - 0.416).abs() < 0.03, "shin {shin}");
    assert_eq!(y.eval("return log.fall, log.rest"), "1 1");
    assert_eq!(y.eval("return held:rise()"), "true");
    y.run(4.0);
    assert_eq!(y.eval("return held.down"), "false");
    assert!(y.num("held:bone('head').y") > 1.4);
}
#[test]
fn a_falling_man_without_his_collider_still_falls() {
    let own = "collider = { shape = \"capsule\", size = [0.3, 0.6], offset = [0, 0.9, 0] }\n";
    let mut y = Yard::new("bodyless", &format!("{HELD}{own}"));
    y.run(0.3);
    y.eval("held:fall{ vel = v3(0, 1, 3) }");
    y.run(0.2);
    y.eval("held:collider(false)");
    y.run(3.0);
    assert_eq!(y.eval("return held.down"), "true");
    let head = y.num("held:bone('head').y");
    assert!(head < 0.45, "the head is still at {head} m");
}
#[test]
fn a_place_that_is_not_a_number_changes_nothing() {
    let box_ = "[[entity]]\nname = \"box\"\npos = [2, 0.5, 0]\n\
                collider = { shape = \"box\", size = [0.5, 0.5, 0.5] }\n";
    let mut y = Yard::new("nan", box_);
    y.eval("world:find('box').pos = v3(0/0, 1, 0)");
    y.run(0.1);
    let (a, b) = (y.num("world:find('box').pos.x"), y.num("world:find('box').pos.y"));
    assert!((a - 2.0).abs() < 1e-4 && (b - 0.5).abs() < 1e-4, "it is at {a} {b}");
    assert_eq!(y.eval("return pcall(function() world:gravity(v3(0/0, 0, 0)) end)").split(' ').next(), Some("false"));
}
#[test]
fn a_thrown_man_catches_himself_in_the_air() {
    let mut y = Yard::new("recover", HELD);
    y.run(0.3);
    y.eval("held:fall{ vel = v3(0, 6, -3) }");
    y.run(0.4);
    let before = y.num("held:bone('hips').y");
    y.eval("held:stand(0.4)");
    y.run(1.0 / 60.0);
    let after = y.num("held:bone('hips').y");
    assert!((before - after).abs() < 0.15, "the hips jump from {before} to {after}");
    assert_eq!(y.eval("return held.down"), "false");
    y.run(2.0);
    let (head, z) = (y.num("held:bone('head').y"), y.num("held.pos.z"));
    assert!(head > 1.4 && z < -1.0, "the head is at {head}, he flew to z = {z}");
}
#[test]
fn a_lame_arm_hangs_until_it_is_healed() {
    let mut y = Yard::new("slack", HELD);
    y.run(0.3);
    y.eval("held:slack('arm_l', 0.95)");
    y.run(1.0);
    let lame = |y: &Yard| y.g.world.borrow().entities.iter().any(|e| e.char.as_ref().is_some_and(|c| c.doll.is_some()));
    assert!(lame(&y) && y.num("held:bone('head').y") > 1.4);
    assert!(y.num("held:bone('hand_l').y - held:bone('arm_l').y") < -0.3, "the arm does not hang");
    // Ein Sturz ändert daran nichts
    y.eval("held:fall{}");
    y.run(1.0);
    y.eval("held:stand()");
    y.run(0.5);
    assert!(lame(&y) && y.eval("return held.down") == "false");
    y.eval("held:slack(nil, 0)");
    y.run(1.0);
    assert!(!lame(&y), "the arm stays lame");
}
#[test]
fn a_hit_on_the_arm_leaves_the_man_standing() {
    let mut y = Yard::new("strike", HELD);
    y.run(0.3);
    let arm = y.num("held:bone('hand_l').z");
    let leg = y.num("held:bone('foot_r').z");
    y.eval("held:strike(held:bone('fore_l'), v3(0, 0, 12), 0.3)");
    y.run(0.12);
    assert!((y.num("held:bone('hand_l').z") - arm).abs() > 0.08, "the arm does not give way");
    assert!((y.num("held:bone('foot_r').z") - leg).abs() < 0.02, "the leg moves with it");
    assert_eq!(y.eval("return held.down"), "false");
    y.run(1.5);
    assert!((y.num("held:bone('hand_l').z") - arm).abs() < 0.05, "the arm does not come back");
}
#[test]
fn a_ball_breaks_a_hole_into_a_wall_and_flies_on() {
    let wall = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\ncollider = { shape = \"box\", size = [2, 1, 0.15], \
                offset = [0, 1, 0] }\n[[entity]]\nname = \"ball\"\npos = [0, 1.2, 6]\nmass = 60\n\
                collider = { shape = \"sphere\", size = [0.18], fast = true }\n";
    let mut y = Yard::new("wall", wall);
    y.run(0.1);
    y.eval("world:find('ball').speed = v3(0, 2, -48)");
    y.run(1.0);
    assert_eq!(y.eval("return world:find('wall').broken"), "true");
    let left = y.num("world:find('wall').standing");
    assert!((0.3..0.98).contains(&left), "{left} of the wall stands");
    let z = y.num("world:find('ball').pos.z");
    assert!(z < -0.6, "the ball stopped at {z}");
    assert!(y.num("log['break']") >= 1.0);
}
#[test]
fn a_wall_cracks_before_it_breaks() {
    let wall = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\ncollider = { shape = \"box\", size = [2, 1, 0.15], \
                offset = [0, 1, 0] }\n";
    let mut y = Yard::new("crack", wall);
    y.run(0.1);
    // Immer etwas fester, bis der erste Riss aufgeht
    let hits = "for k = 1, 60 do\nworld:find('wall'):smash(v3(0, 1, 0.15), v3(0, 0, -4 * k), 0.3)\n\
                if world:find('wall').broken then return -k end\nwait(0.02)\nif log.crack > 0 then return k end\nend";
    y.eval(&format!("go(function() found = (function() {hits} end)() end)"));
    y.run(1.6);
    assert!(y.num("found or 0") > 0.0, "it breaks without a crack before");
    let cracked = |y: &Yard| {
        let w = y.g.world.borrow();
        w.entities.iter().any(|e| w.wrecks.cracked(e).is_some())
    };
    assert!(cracked(&y), "nobody sees the crack");
    assert_eq!(y.eval("return world:find('wall').broken"), "false");
    y.eval("world:find('wall'):mend()");
    assert!(!cracked(&y));
}
#[test]
fn what_falls_out_of_a_wall_stays_down() {
    let wall = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\ncollider = { shape = \"box\", size = [2, 1, 0.15], \
                offset = [0, 1, 0] }\n[[entity]]\nname = \"ball\"\npos = [0, 1.1, 6]\nmass = 70\n\
                collider = { shape = \"sphere\", size = [0.2], fast = true }\n";
    let mut y = Yard::new("down", wall);
    y.run(0.1);
    y.eval("world:find('ball').speed = v3(0, 0, -46)");
    let mut last: Vec<glam::Vec3> = vec![];
    for t in 0..150 {
        y.run(1.0 / 60.0);
        let now: Vec<_> = y.g.world.borrow().wrecks.list.values().flat_map(|w| w.places()).collect();
        // Kurz nach dem Treffer fliegen Splitter, danach fällt alles nur noch
        if t > 30 && now.len() == last.len() {
            let up = now.iter().zip(&last).map(|(a, b)| (a.y - b.y) * 60.0).fold(0.0, f32::max);
            assert!(up < 1.8, "a piece jumps up with {up} m/s after {} s", t as f32 / 60.0);
        }
        last = now;
    }
    assert!(!last.is_empty());
}
#[test]
fn a_jar_bursts_on_the_ground_but_not_from_a_small_height() {
    let jar = |h: f32| {
        format!(
            "[[entity]]\nname = \"jar\"\nmodel = \"jar\"\npos = [0, {h}, 0]\nmass = 3\n\
             collider = {{ shape = \"box\", size = [0.15, 0.2, 0.15], offset = [0, 0.2, 0] }}\n"
        )
    };
    let mut y = Yard::new("jar_low", &jar(0.04));
    y.run(1.0);
    assert_eq!(y.eval("return world:find('jar').broken"), "false");
    let mut y = Yard::new("jar_high", &jar(3.0));
    y.run(1.5);
    assert_eq!(y.eval("return world:find('jar').broken"), "true");
    y.eval("world:find('jar'):mend()");
    assert_eq!(y.eval("return world:find('jar').broken"), "false");
}
#[test]
fn a_tower_falls_when_its_foot_is_gone() {
    let tower = "[[entity]]\nname = \"t\"\nmodel = \"tower\"\ncollider = { shape = \"box\", size = [0.2, 1.5, 0.2], \
                 offset = [0, 1.5, 0] }\n";
    let mut y = Yard::new("tower", tower);
    y.eval("world:find('t'):smash(v3(0, 0.3, 0.2), v3(0, 0, -2600), 0.35)");
    y.run(2.5);
    let left = y.num("world:find('t').standing");
    assert!(left < 0.3, "{left} of the tower still stands");
}
#[test]
fn what_nothing_carries_any_more_falls_and_so_does_what_stood_on_it() {
    let thing = |name: &str, pos: &str, size: &str, more: &str| {
        format!("[[entity]]\nname = \"{name}\"\npos = {pos}\n{more}\ncollider = {{ shape = \"box\", size = {size} }}\n")
    };
    let scene = [
        thing("left", "[-1.8, 1, 0]", "[0.15, 1, 0.15]", ""),
        thing("right", "[1.8, 1, 0]", "[0.15, 1, 0.15]", ""),
        thing("beam", "[0, 2.1, 0]", "[2, 0.1, 0.1]", "falls = 80"),
        thing("top", "[0, 2.5, 0]", "[0.3, 0.3, 0.3]", "falls = 30"),
        thing("cloud", "[6, 4, 0]", "[0.3, 0.3, 0.3]", "falls = 5"),
        thing("stays", "[9, 4, 0]", "[0.3, 0.3, 0.3]", ""),
    ];
    let mut y = Yard::new("statics", &scene.concat());
    y.run(1.5);
    let high = |y: &mut Yard, n: &str| y.num(&format!("world:find('{n}').pos.y"));
    assert!(high(&mut y, "beam") == 2.1 && high(&mut y, "top") == 2.5 && high(&mut y, "stays") == 4.0);
    assert!(high(&mut y, "cloud") < 0.5, "it hung in the air from the start");
    y.eval("world:find('right'):remove()");
    y.run(2.0);
    let (beam, top) = (high(&mut y, "beam"), high(&mut y, "top"));
    assert!(beam < 1.5 && top < 2.0, "beam {beam}, top {top}");
}
#[test]
fn the_same_input_gives_the_same_world() {
    let scene = format!(
        "{HELD}pos = [0, 0, 3]\n[[entity]]\nname = \"wall\"\nmodel = \"wall\"\n\
         collider = {{ shape = \"box\", size = [2, 1, 0.15], offset = [0, 1, 0] }}\n"
    );
    let run = |name: &str| {
        let mut y = Yard::new(name, &scene);
        y.run(0.2);
        y.eval("held:fall{ vel = v3(1, 2, 3) }; world:blast{ pos = v3(0, 1, 1), power = 9000, radius = 4 }");
        y.run(2.0);
        let g = y.g.world.borrow();
        let bones = g.entities.iter().filter_map(|e| Some(format!("{:?}", e.char.as_ref()?.anim.global)));
        let all: Vec<String> = bones.collect();
        let stones: Vec<String> = g.wrecks.list.values().map(|w| format!("{:?}", w.places())).collect();
        assert!(!stones.is_empty());
        (all, stones)
    };
    assert!(run("same_a") == run("same_b"));
}
