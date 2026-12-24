//! Ganze Wege im echten Spielablauf: über Mauern, an Kanten, Fels und Leitern, und in jedem Bild nachgemessen.
mod line;
mod loss;
mod ride;
mod seed;

use super::probe::{boxes, hilfe};
use glam::Vec3;

/// Kasten: Mitte, halbe Kanten
type Kasten = ([f32; 3], [f32; 3]);

struct Probe {
    l: hilfe::Lauf,
    deep: (f32, String),
    slip: f32,
    miss: f32,
    seen: Vec<String>,
    jerk: f32,
    last: f32,
    old: Option<[Vec3; 8]>,
}
impl Probe {
    /// Steht bei z = 9 und blickt nach −z
    fn new(name: &str, all: &[Kasten], setup: &str) -> Self {
        let mut l = boxes(name, all);
        l.eval(&format!("held:traverse(); {setup}"));
        l.eval("told = {}; on('traverse', function(e) table.insert(told, e.what) end)");
        Self { l, deep: (0.0, String::new()), slip: 0.0, miss: 0.0, seen: vec![], jerk: 0.0, last: 0.0, old: None }
    }
    /// `s` Sekunden lang so steuern. `once` gilt nur im ersten Bild
    fn run(&mut self, s: f32, held: &str, once: &str) -> Vec3 {
        let n = (s / self.l.dt).round() as usize;
        for k in 0..n {
            let more = if k == 0 { once } else { "" };
            let walk = "if held:moving() ~= 'foot' then return end \
                        local w = v3((o.x or 0), 0, -(o.y or 0)); held.vel = w * 4.5; \
                        if vector.magnitude(w) > 0.3 and held.grounded then turn(held, yaw_to(v3(), w), 540, 1 / 60) end";
            self.l.eval(&format!("local o = {{ view = v3(0,0,-1), {held} {more} }}; held:steer(o); {walk}"));
            self.l.tick();
            let r = "return table.concat({ g.deep, g.slip, g.miss, g.part, g.limb }, ' ')";
            let r = self.l.eval(&format!("local g = held:grips(); {r}"));
            let v: Vec<&str> = r.trim_matches('"').split(' ').collect();
            let num = |k: usize| v[k].parse::<f32>().unwrap();
            let mode = self.l.eval("return held:moving()").trim_matches('"').to_string();
            // Ein einzelnes Bild darf einen Zentimeter streifen
            let deep = num(0).min(std::mem::replace(&mut self.last, num(0)) + 0.01);
            if deep > self.deep.0 {
                self.deep = (deep, format!("{} in {mode}", v.get(3).unwrap_or(&"")));
            }
            (self.slip, self.miss) = (self.slip.max(num(1)), self.miss.max(num(2)));
            if self.seen.last() != Some(&mode) {
                self.seen.push(mode);
            }
            let w = self.l.g.world.borrow();
            let c = w.get(w.find("held").unwrap()).unwrap().char.as_ref().unwrap();
            let bones = ["hips", "head", "hand_l", "foot_r", "foot_l", "shin_l", "shin_r", "fore_l"];
            let now = bones.map(|b| c.anim.bone_pos(b).unwrap());
            drop(w);
            let far = self.old.map_or([0.0; 8], |o| std::array::from_fn(|k| now[k].distance(o[k])));
            let (t, most) = (self.l.film.len() as f32 * self.l.dt, far.iter().copied().fold(0.0, f32::max));
            // Beim Start stellt sie sich erst hin
            if t > 0.3 {
                self.jerk = self.jerk.max(most);
            }
            if num(0) > 0.02 || num(1) > 0.008 || num(2) > 0.02 || most > 0.2 {
                let p = self.l.film.last().unwrap().pos;
                println!("{t:.2} s {} at {p:.2}: {r}, moved {far:.2?}", self.seen.last().unwrap());
            }
            self.old = Some(now);
        }
        self.l.film.last().unwrap().pos
    }
    /// So steuern, bis sie diesen Zustand erreicht, höchstens `s` Sekunden
    fn until(&mut self, s: f32, held: &str, once: &str, mode: &str) -> Vec3 {
        let n = (s / self.l.dt / 3.0) as usize;
        for k in 0..n {
            let at = self.run(self.l.dt * 3.0, held, if k == 0 { once } else { "" });
            if self.seen.last().is_some_and(|m| m == mode) {
                return at;
            }
        }
        panic!("never '{mode}' within {s} s: {:?} at {}", self.seen, self.l.film.last().unwrap().pos);
    }
    /// Nichts steckt im Stein, nichts rutscht, nichts springt
    fn clean(&self) {
        assert!(self.deep.0 < 0.03, "{} m deep: {}; {:?}", self.deep.0, self.deep.1, self.seen);
        assert!(self.slip < 0.012, "a grip slipped {} m; {:?}", self.slip, self.seen);
        assert!(self.miss < 0.03, "a limb missed its grip by {} m; {:?}", self.miss, self.seen);
        assert!(self.jerk < 0.30, "something jumped {} m in one frame; {:?}", self.jerk, self.seen);
    }
    fn saw(&self, what: &str) {
        assert!(self.seen.iter().any(|s| s == what), "never '{what}': {:?}", self.seen);
    }
}

#[test]
fn a_low_wall_is_vaulted_and_a_table_is_climbed() {
    let mut p = Probe::new("mauer2", &[([0.0, 0.5, 4.0], [2.0, 0.5, 0.2]), ([0.0, 0.45, -3.0], [2.0, 0.45, 2.0])], "");
    let at = p.run(2.2, "y = 1,", "");
    p.saw("vault");
    assert!(at.y.abs() < 0.05 && at.z < 2.5, "{at}");
    p.until(1.8, "y = 1,", "", "step_up");
    let at = p.until(1.8, "y = 1,", "", "foot");
    assert!((at.y - 0.9).abs() < 0.03, "{at}");
    p.clean();
}
#[test]
fn a_high_wall_is_mantled() {
    let mut p = Probe::new("hoch", &[([0.0, 1.0, 4.0], [2.0, 1.0, 2.0])], "");
    p.run(0.9, "y = 1,", "");
    let at = p.run(2.2, "", "jump = true,");
    p.saw("mantle");
    assert!((at.y - 2.0).abs() < 0.03, "{at} {:?}", p.seen);
    p.clean();
}
#[test]
fn ledges_carry_around_corners_and_up() {
    // Turm mit einer Kante in 2,9 m, dahinter flach
    let mut p = Probe::new("turm", &[([0.0, 1.45, 5.0], [1.2, 1.45, 1.2])], "");
    p.run(0.55, "y = 1,", "");
    let at = p.run(1.4, "", "jump = true,");
    p.saw("hang");
    assert!((at.y - (2.9 - 1.84)).abs() < 0.03, "{at} {:?}", p.seen);
    let r = p.run(3.4, "x = 1,", "");
    assert!(r.x > 1.4 && r.z < 6.0, "around the corner: {r}");
    let up = p.until(2.4, "y = 1,", "", "foot");
    assert!((up.y - 2.9).abs() < 0.03, "{up} {:?}", p.seen);
    p.clean();
}
#[test]
fn a_narrow_shelf_is_a_step_on_the_way_up() {
    // Kante in 2,9 m, darüber nur 28 cm Platz und dann die nächste
    let mut p =
        Probe::new("absatz", &[([0.0, 1.45, 4.72], [2.0, 1.45, 1.0]), ([0.0, 2.0, 4.44], [2.0, 2.05, 1.0])], "");
    p.run(0.6, "y = 1,", "");
    p.until(2.0, "", "jump = true,", "hang");
    p.run(0.4, "", "");
    let at = p.until(4.0, "y = 1,", "", "foot");
    assert!((at.y - 4.05).abs() < 0.03, "{at} {:?}", p.seen);
    p.clean();
}
#[test]
fn a_marked_wall_is_climbed_to_the_top() {
    let mark = "for _, e in world:all() do if e.pos.y > 1.9 then e.climb = true end end";
    let mut p = Probe::new("wand", &[([0.0, 3.0, 4.0], [3.0, 3.0, 1.0])], mark);
    p.run(1.2, "y = 1,", "");
    p.saw("climb");
    let at = p.run(1.6, "x = 1,", "");
    assert!(at.x > 0.8 && at.y > 0.1, "{at}");
    let at = p.until(9.0, "y = 1,", "", "foot");
    assert!((at.y - 6.0).abs() < 0.03, "{at} {:?}", p.seen);
    p.clean();
}
#[test]
fn a_gap_is_jumped_and_a_wide_one_caught() {
    let all = [([0.0, 1.5, 8.0], [2.0, 1.5, 3.0]), ([0.0, 1.5, -1.0], [2.0, 1.5, 3.2])];
    let mut p = Probe::new("luecke", &all, "held:teleport(v3(0, 3, 9))");
    p.run(0.8, "y = 1,", "");
    let at = p.run(1.4, "y = 1,", "jump = true,");
    assert!((at.y - 3.0).abs() < 0.03 && at.z < 2.3, "{at} {:?}", p.seen);
    p.clean();
}
#[test]
fn a_ladder_leads_up_and_down() {
    let mut p = Probe::new("leiter", &[([0.0, 2.0, 4.0], [2.0, 2.0, 1.0])], "");
    p.l.eval("world:spawn{ pos = v3(0, 0, 5.12), rot = {180, 0, 0}, ladder = { height = 4.2 } }");
    p.run(1.0, "y = 1,", "");
    p.saw("ladder");
    let at = p.until(5.0, "y = 1,", "", "foot");
    assert!((at.y - 4.0).abs() < 0.03, "{at} {:?}", p.seen);
    p.until(2.0, "y = -1,", "drop = true,", "ladder");
    let at = p.until(7.0, "y = -1,", "", "foot");
    assert!(at.y.abs() < 0.03, "{at} {:?}", p.seen);
    p.clean();
}
#[test]
fn a_narrow_gap_is_squeezed_through() {
    let all = [([-1.24, 1.5, 4.0], [1.0, 1.5, 2.0]), ([1.24, 1.5, 4.0], [1.0, 1.5, 2.0])];
    let mut p = Probe::new("spalte", &all, "");
    let at = p.run(9.0, "y = 1,", "");
    p.saw("squeeze");
    assert!(at.z < 1.5 && at.x.abs() < 0.3, "{at} {:?}", p.seen);
    p.clean();
}
#[test]
fn a_beam_is_crossed_with_one_foot_before_the_other() {
    let all = [([0.0, 1.5, 9.5], [2.0, 1.5, 1.5]), ([0.05, 2.9, 5.0], [0.12, 0.1, 3.2])];
    let mut p = Probe::new("balken", &all, "held:teleport(v3(0.02, 3, 9))");
    let at = p.run(3.0, "y = 1,", "");
    assert!((at.y - 3.0).abs() < 0.03 && at.z < 5.5, "{at}");
    assert!((at.x - 0.05).abs() < 0.06, "stays in the middle: {at}");
}
