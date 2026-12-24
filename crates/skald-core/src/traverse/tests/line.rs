//! Am Seil, am geworfenen Haken und im Wasser.
use super::Probe;
use crate::script::Game;
use glam::Vec3;
use skald_asset::{Bone, MeshInfo};
use skald_render::{WaterDesc, WaterSet};
use std::sync::Arc;

/// Dieselbe Welt, dazu eine Seilfigur aus einer Kette von Knochen, `long` Meter
fn rope(name: &str, all: &[super::Kasten], long: f32, setup: &str) -> Probe {
    let mut p = Probe::new(name, all, "");
    let bone = |k: usize| Bone {
        name: format!("b_{k}"),
        parent: k as i32 - 1,
        pos: if k == 0 { Vec3::ZERO } else { Vec3::NEG_Y * long / 8.0 },
        rot: Default::default(),
    };
    let mut m = MeshInfo::default();
    m.bones = (0..9).map(bone).collect();
    p.l.a.models.insert("leine".into(), Arc::new(m));
    let file = std::env::temp_dir().join(format!("skald_laufen_kante_{name}/games/t/characters/leine.toml"));
    std::fs::write(file, "model = \"leine\"\nbody = \"b\"\nradius = 0.02\nheight = 0.1\n").unwrap();
    p.l.g = Game::new(&p.l.a, "s", Default::default()).unwrap();
    p.l.eval(&format!("told = {{}}; held:traverse(); {setup}"));
    p
}

#[test]
fn a_rope_is_climbed_and_swings() {
    let mut p = rope("seil", &[], 7.0, "");
    p.l.eval("line = world:spawn{ character = 'leine', pos = v3(0, 8, 7.6), rope = {} }");
    p.run(0.3, "", "");
    p.until(2.0, "y = 1,", "jump = true,", "rope");
    let low = p.run(0.5, "", "");
    let high = p.run(2.0, "y = 1,", "");
    assert!(high.y - low.y > 1.0, "{low} {high}");
    // Im Takt Schwung holen
    let mut far = 0.0f32;
    for _ in 0..240 {
        let forward = p.l.eval("return held.vel.z < 0.2").contains("true");
        let at = p.run(1.0 / 60.0, if forward { "y = 1, fast = true," } else { "y = -1, fast = true," }, "");
        far = far.max((at.z - 7.6).abs());
    }
    assert!(far > 1.2, "swings only {far} m");
    p.until(1.0, "", "jump = true,", "foot");
    p.clean();
}
#[test]
fn two_hang_on_one_rope_and_neither_climbs_through_the_other() {
    let mut p = rope("zu_zweit", &[], 9.0, "");
    p.l.eval("line = world:spawn{ character = 'leine', pos = v3(0, 10, 7.6), rope = {} }");
    p.l.eval("two = world:spawn{ character = 'mensch', pos = v3(0, 0, 12) }; two:traverse()");
    p.run(0.3, "", "");
    p.until(2.0, "y = 1,", "jump = true,", "rope");
    // Solange der erste noch dort hängt, wo die Hände des zweiten hinkämen, bekommt der das Seil nicht
    p.l.eval("two:teleport(v3(0, 0, 8.1))");
    p.l.eval("two:steer{ y = 1, view = v3(0, 0, -1), jump = true }");
    p.run(0.3, "", "");
    assert_ne!(p.l.eval("return two:moving()").trim_matches('"'), "rope");
    p.run(4.5, "y = 1,", "");
    p.l.eval("two:teleport(v3(0, 0, 8.1))");
    p.run(0.6, "", "");
    p.l.eval("two:steer{ y = 1, view = v3(0, 0, -1), jump = true }");
    p.run(0.3, "", "");
    assert_eq!(p.l.eval("return two:moving()").trim_matches('"'), "rope");
    // Der untere will hinauf, der obere hinab
    for _ in 0..240 {
        p.l.eval("two:steer{ y = 1, view = v3(0, 0, -1) }");
        p.run(1.0 / 60.0, "y = -1,", "");
        let gap: f32 = p.l.eval("return held.pos.y - two.pos.y").parse().unwrap();
        assert!(gap > 1.4, "only {gap} m apart");
    }
    assert_eq!(p.l.eval("return held:moving() .. ' ' .. two:moving()").trim_matches('"'), "rope rope");
    // Unter dem oberen geht das Seil durch die Hände des unteren
    let w = p.l.g.world.borrow();
    let c = w.entities.iter().find_map(|e| e.rope.as_deref()).unwrap();
    assert_eq!(c.on.len(), 2);
    assert!(c.on.iter().all(|l| c.at(l.s).distance(l.hand) < 0.15), "{:?}", c.on);
    drop(w);
    // Lässt der untere los, schwingt der obere allein weiter
    p.l.eval("two:release()");
    p.run(0.2, "", "");
    assert_eq!(p.l.eval("return held:moving()").trim_matches('"'), "rope");
}
#[test]
fn a_hook_is_thrown_and_stays_where_it_caught() {
    let mut p = rope("haken", &[([0.0, 1.5, 9.5], [2.0, 1.5, 1.5])], 12.0, "held:teleport(v3(0, 3, 9))");
    p.run(0.4, "", "");
    p.l.eval("line = world:spawn{ character = 'leine', pos = v3(0, 10, 4), rope = {} }");
    assert!(p.l.eval("return held:grapple(line)").contains("true"));
    p.run(0.6, "", "");
    p.saw("rope");
    let at = p.l.eval("return tostring(line.pos)");
    assert_eq!(p.l.eval("return vector.magnitude(line.pos - v3(0, 10, 4)) < 0.01"), "true", "the hook moved to {at}");
    let across = (0..90).map(|_| p.run(1.0 / 60.0, "y = 1, fast = true,", "").z).fold(9.0, f32::min);
    assert!(across < 2.5, "only got to {across}");
    p.clean();
}
#[test]
fn deep_water_is_dived_and_left_over_the_edge() {
    let mut p = Probe::new("becken", &[([0.0, 1.5, 0.0], [4.0, 1.5, 2.0])], "");
    let lake = WaterDesc { pos: Vec3::new(0.0, 2.7, 0.0), size: [60.0, 60.0], ..Default::default() };
    p.l.g.world.borrow_mut().water = Arc::new(WaterSet::new(&[lake]));
    p.until(1.0, "", "", "dive");
    let up = p.until(4.0, "rise = true,", "", "swim");
    assert!((up.y - 1.2).abs() < 0.4, "{up}");
    let low = p.run(1.6, "sink = true,", "");
    p.saw("dive");
    assert!(low.y < up.y - 0.8, "{low}");
    p.until(4.0, "rise = true,", "", "swim");
    p.until(8.0, "y = 1, fast = true,", "", "climb_out");
    let at = p.until(3.0, "y = 1,", "", "foot");
    assert!((at.y - 3.0).abs() < 0.03, "{at} {:?}", p.seen);
    assert!(p.l.eval("return held.wet > 0.9").contains("true"));
    p.clean();
}
