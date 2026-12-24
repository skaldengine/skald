//! Laufproben: Tiere mit zwei bis acht Beinen über ebenen und buckligen Boden, gemessen an ihren Knochen.
use super::{BeastDesc, Tree, desc::Kind};
use crate::anim::{Animator, Clip, Input, Rig};
use glam::{Quat, Vec3};
use skald_asset::Bone;
use std::sync::Arc;

type List = Vec<(String, i32, Vec3)>;
fn add(v: &mut List, name: &str, parent: &str, at: [f32; 3]) {
    let p = v.iter().position(|b| b.0 == parent).map_or(-1, |p| p as i32);
    v.push((name.into(), p, at.into()));
}
pub fn bones(v: &List) -> Vec<Bone> {
    let at = |p: i32| if p >= 0 { v[p as usize].2 } else { Vec3::ZERO };
    v.iter().map(|(n, p, x)| Bone { name: n.clone(), parent: *p, pos: *x - at(*p), rot: Quat::IDENTITY }).collect()
}
/// Vierbeiner, Widerrist bei `h`
pub fn four(h: f32) -> List {
    let mut v = vec![];
    let up = |p: [f32; 3]| p.map(|x| x * h);
    add(&mut v, "root", "", [0.0; 3]);
    add(&mut v, "pelvis", "root", up([0.0, 0.92, 0.50]));
    add(&mut v, "loin", "pelvis", up([0.0, 0.93, 0.20]));
    add(&mut v, "ribs", "loin", up([0.0, 0.92, -0.12]));
    add(&mut v, "withers", "ribs", up([0.0, 0.90, -0.42]));
    add(&mut v, "neck1", "withers", up([0.0, 0.96, -0.62]));
    add(&mut v, "neck2", "neck1", up([0.0, 1.06, -0.78]));
    add(&mut v, "head", "neck2", up([0.0, 1.14, -0.92]));
    add(&mut v, "jaw", "head", up([0.0, 1.08, -0.96]));
    for (s, x) in [("l", -1.0), ("r", 1.0)] {
        add(&mut v, &format!("ear_{s}"), "head", up([0.05 * x, 1.22, -0.92]));
        add(&mut v, &format!("scapula_{s}"), "withers", up([0.09 * x, 0.92, -0.36]));
        add(&mut v, &format!("humerus_{s}"), &format!("scapula_{s}"), up([0.12 * x, 0.66, -0.54]));
        add(&mut v, &format!("radius_{s}"), &format!("humerus_{s}"), up([0.12 * x, 0.50, -0.40]));
        add(&mut v, &format!("carpus_{s}"), &format!("radius_{s}"), up([0.12 * x, 0.19, -0.44]));
        add(&mut v, &format!("paw_{s}"), &format!("carpus_{s}"), up([0.12 * x, 0.05, -0.47]));
        add(&mut v, &format!("femur_{s}"), "pelvis", up([0.10 * x, 0.80, 0.50]));
        add(&mut v, &format!("tibia_{s}"), &format!("femur_{s}"), up([0.11 * x, 0.50, 0.40]));
        add(&mut v, &format!("tarsus_{s}"), &format!("tibia_{s}"), up([0.11 * x, 0.25, 0.66]));
        add(&mut v, &format!("hind_{s}"), &format!("tarsus_{s}"), up([0.11 * x, 0.05, 0.60]));
    }
    for k in 0..5 {
        let p = if k == 0 { "pelvis".into() } else { format!("tail_{}", k - 1) };
        add(&mut v, &format!("tail_{k}"), &p, up([0.0, 0.90 - 0.10 * k as f32, 0.66 + 0.05 * k as f32]));
    }
    v
}
/// Käfer und Spinnen: `rows` Beinpaare rund um den Leib
fn bug(rows: usize) -> List {
    let mut v = vec![];
    add(&mut v, "root", "", [0.0; 3]);
    add(&mut v, "abdomen", "root", [0.0, 0.5, 0.3]);
    add(&mut v, "thorax", "abdomen", [0.0, 0.5, -0.3]);
    add(&mut v, "head", "thorax", [0.0, 0.5, -0.6]);
    for r in 0..rows {
        let z = -0.3 + 0.6 * r as f32 / (rows - 1) as f32;
        for (s, x) in [("l", -1.0), ("r", 1.0)] {
            let to = Vec3::new(x, 0.0, z * 2.2).normalize();
            let hip = Vec3::new(0.2 * x, 0.5, z);
            let hold = if z < 0.0 { "thorax" } else { "abdomen" };
            for (k, (out, y)) in [(0.0, 0.5), (0.45, 0.95), (0.95, 0.55), (1.15, 0.03)].into_iter().enumerate() {
                let p = if k == 0 { hold.into() } else { format!("leg{r}{s}_{}", k - 1) };
                add(&mut v, &format!("leg{r}{s}_{k}"), &p, (hip.with_y(y) + to * out).into());
            }
        }
    }
    v
}
fn bird() -> List {
    let mut v = vec![];
    add(&mut v, "root", "", [0.0; 3]);
    add(&mut v, "hips", "root", [0.0, 0.62, 0.10]);
    add(&mut v, "chest", "hips", [0.0, 0.70, -0.15]);
    add(&mut v, "neck", "chest", [0.0, 0.85, -0.25]);
    add(&mut v, "head", "neck", [0.0, 1.05, -0.30]);
    for (s, x) in [("l", -0.1), ("r", 0.1)] {
        add(&mut v, &format!("thigh_{s}"), "hips", [x, 0.58, 0.05]);
        add(&mut v, &format!("shin_{s}"), &format!("thigh_{s}"), [x, 0.42, -0.10]);
        add(&mut v, &format!("shank_{s}"), &format!("shin_{s}"), [x, 0.24, 0.12]);
        add(&mut v, &format!("foot_{s}"), &format!("shank_{s}"), [x, 0.03, 0.02]);
    }
    v
}

fn animator(v: &List, kind: Kind) -> Animator {
    let desc = BeastDesc { kind, ..BeastDesc::default() };
    Animator::new(Arc::new(Rig::beast(&bones(v), &desc, &[]).unwrap()), Arc::new(Clip::empty()))
}
/// Hügel, damit die Beine etwas zu tun haben
fn hills(x: f32, z: f32) -> (f32, Vec3) {
    let y = 0.12 * (x * 1.3).sin() + 0.10 * (z * 1.7).cos();
    (y, Vec3::new(-0.156 * (x * 1.3).cos(), 1.0, 0.17 * (z * 1.7).sin()).normalize())
}
fn flat(_: f32, _: f32) -> (f32, Vec3) {
    (0.0, Vec3::Y)
}

/// Was ein Lauf ergab, Längen in Hüfthöhen
#[derive(Debug, Default)]
struct Run {
    /// Weiteste Strecke, die eine Zehenspitze während eines Stands rutscht
    slide: f32,
    /// Tiefster Punkt einer Zehenspitze unter dem Boden
    sink: f32,
    /// Bild und Bein, wo es am weitesten rutscht, Bild und Knochen beim größten Sprung
    whom: [(usize, usize); 2],
    /// Größter Sprung eines Knochens zwischen zwei Bildern über das Körpertempo hinaus, je Sekunde
    jerk: f32,
    steps: usize,
    /// Wenigste und meiste Füße am Boden in der zweiten Hälfte
    down: [usize; 2],
    pace: &'static str,
    /// Höhe der Brust: kleinste und größte
    chest: [f32; 2],
}
fn run(a: &mut Animator, secs: f32, ground: fn(f32, f32) -> (f32, Vec3), go: impl Fn(f32) -> (f32, f32)) -> Run {
    let dt = 1.0 / 60.0;
    let plan = a.rig.beast.clone().unwrap();
    let hoof = if plan.kind == Kind::Horse { 0.05 } else { 0.075 };
    let mut r = Run { down: [99, 0], chest: [f32::MAX, 0.0], ..Run::default() };
    let (mut pos, mut yaw) = (Vec3::ZERO, 0.0f32);
    let mut held: Vec<Option<Vec3>> = vec![None; plan.legs.len()];
    let mut last: Vec<Vec3> = vec![];
    let n = (secs / dt) as usize;
    for k in 0..n {
        let (speed, spin) = go(k as f32 * dt);
        yaw += spin * dt;
        let vel = Quat::from_rotation_y(yaw.to_radians()) * Vec3::NEG_Z * speed;
        pos += vel * dt;
        pos.y = ground(pos.x, pos.z).0;
        let i = Input { pos, yaw, scale: 1.0, vel, ..Default::default() };
        a.solve(&i, dt, &ground, None);
        assert!(a.global.iter().all(|g| g.0.is_finite() && g.1.is_finite()), "broken at frame {k}");
        r.steps += a.falls.len();
        let on: Vec<usize> = (0..a.beast.feet.len()).filter(|k| a.beast.feet[*k].air.is_none()).collect();
        for (j, l) in plan.legs.iter().enumerate() {
            let (q, p) = a.global[l.foot];
            let tip = p + q * Vec3::new(0.0, -a.rig.bind[l.foot].y, -hoof * plan.h);
            r.sink = r.sink.max((ground(tip.x, tip.z).0 - tip.y) / plan.h);
            held[j] = on.contains(&j).then(|| held[j].unwrap_or(tip));
            let slide = held[j].map_or(0.0, |h| h.distance(tip) / plan.h);
            if slide > r.slide {
                (r.slide, r.whom[0]) = (slide, (k, j));
            }
        }
        if k > n / 2 {
            r.down = [r.down[0].min(on.len()), r.down[1].max(on.len())];
            let y = a.global[*plan.spine.last().unwrap()].1.y - pos.y;
            r.chest = [r.chest[0].min(y), r.chest[1].max(y)];
        }
        let now: Vec<Vec3> = a.global.iter().map(|g| g.1 - pos).collect();
        for (b, (x, y)) in last.iter().zip(&now).enumerate() {
            let jerk = (x.distance(*y) / dt - speed * 2.8) / plan.h;
            if jerk > r.jerk {
                (r.jerk, r.whom[1]) = (jerk, (k, b));
            }
        }
        last = now;
    }
    r.pace = a.beast.pace();
    r
}

#[test]
fn roles_are_found_without_help() {
    let find = |v: &List| {
        let (names, parent, bind) = (
            v.iter().map(|b| b.0.clone()).collect::<Vec<_>>(),
            v.iter().map(|b| b.1).collect::<Vec<_>>(),
            v.iter().map(|b| b.2).collect::<Vec<_>>(),
        );
        let f = Tree { names: &names, parent: &parent, bind: &bind }.find().unwrap();
        let say = |l: &[usize]| l.iter().map(|b| names[*b].clone()).collect::<Vec<_>>().join(" ");
        (f.clone(), say(&f.spine), say(&f.neck), say(&f.tail), f.head.map(|h| names[h].clone()))
    };
    let (f, spine, neck, tail, head) = find(&four(1.0));
    assert_eq!(f.legs.len(), 4);
    assert!(f.legs[..2].iter().all(|l| l.girdle.is_some()) && f.legs[2..].iter().all(|l| l.girdle.is_none()));
    assert_eq!((spine.as_str(), neck.as_str()), ("pelvis loin ribs withers", "neck1 neck2"));
    assert_eq!((tail.as_str(), head.as_deref()), ("tail_0 tail_1 tail_2 tail_3 tail_4", Some("head")));
    assert_eq!((f.ears.len(), f.jaw.is_some()), (2, true));
    // Nichtssagende Namen: die Form reicht
    let mut plain = four(1.0);
    plain.iter_mut().enumerate().for_each(|(k, b)| b.0 = format!("bone{k}"));
    let (g, ..) = find(&plain);
    assert_eq!((g.legs.len(), &g.spine, &g.neck, &g.tail), (4, &f.spine, &f.neck, &f.tail));
    for (v, legs) in [(bug(3), 6), (bug(4), 8), (bird(), 2)] {
        assert_eq!(find(&v).0.legs.len(), legs);
    }
}

#[test]
fn feet_never_slide() {
    let mut out = String::new();
    let mut bad = vec![];
    for (name, v, kind, speeds) in [
        ("wolf", four(0.8), Kind::Dog, vec![0.0, 0.7, 1.3, 2.4, 4.8, 8.5]),
        ("cat", four(0.9), Kind::Cat, vec![0.7, 1.3, 2.8, 5.0, 9.0]),
        ("horse", four(1.6), Kind::Horse, vec![0.0, 1.5, 2.2, 3.6, 6.5, 11.0]),
        ("beetle", bug(3), Kind::Insect, vec![0.0, 0.6, 1.8]),
        ("spider", bug(4), Kind::Insect, vec![0.0, 0.6, 2.2]),
        ("bird", bird(), Kind::Bird, vec![0.0, 0.8, 3.0]),
    ] {
        for (land, ground) in [("flat", flat as fn(f32, f32) -> (f32, Vec3)), ("hills", hills)] {
            for v0 in &speeds {
                let mut a = animator(&v, kind);
                let r = run(&mut a, 8.0, ground, |_| (*v0, 0.0));
                out += &format!("{name:7} {land:5} {v0:4.1} {r:?}\n");
                if r.slide > 0.02 || r.sink > 0.03 || r.jerk > 12.0 || (*v0 > 0.0) != (r.steps > 0) {
                    bad.push(format!("{name} {land} {v0}"));
                }
            }
        }
    }
    println!("{out}");
    assert!(bad.is_empty(), "{bad:?}\n{out}");
}

#[test]
fn paces_follow_the_speed() {
    let mut a = animator(&four(0.8), Kind::Dog);
    let mut seen = vec![];
    for v in [0.0, 1.0, 1.45, 2.6, 5.0, 8.0] {
        seen.push(run(&mut a, 3.0, flat, |_| (v, 0.0)).pace);
    }
    assert_eq!(seen, ["stand", "walk", "amble", "trot", "canter", "gallop"]);
    // Beschleunigen, wenden, anhalten: nie rutscht etwas, nie reißt etwas
    for kind in [Kind::Dog, Kind::Horse, Kind::Cat] {
        let mut a = animator(&four(0.9), kind);
        let r = run(&mut a, 16.0, hills, |t| {
            let speed = if t < 7.0 { t * 1.4 } else { (14.0 - t).max(0.0) * 1.4 };
            (speed, if t > 14.0 { 0.0 } else { 70.0 * (t * 1.1).sin() })
        });
        println!("{kind:?} {r:?}");
        assert!(r.slide < 0.03 && r.sink < 0.04 && r.jerk < 14.0 && r.pace == "stand", "{kind:?} {r:?}");
    }
}

#[test]
fn a_blow_fades_out_even_with_seven_poses_per_second() {
    let mut a = animator(&four(1.6), Kind::Horse);
    let i = Input { scale: 1.0, ..Default::default() };
    let chest = |a: &Animator| a.global[*a.rig.beast.as_ref().unwrap().spine.last().unwrap()].1;
    a.solve(&i, 0.133, &flat, None);
    let rest = chest(&a);
    a.flinch(Vec3::X * 8.0);
    a.beast.land(-6.0);
    for k in 0..44 {
        a.solve(&i, 0.133, &flat, None);
        assert!(k < 40 || chest(&a).distance(rest) < 0.08, "{k}: {} {rest}", chest(&a));
    }
}

#[test]
fn turning_on_the_spot_steps() {
    let mut a = animator(&four(0.8), Kind::Dog);
    let r = run(&mut a, 4.0, flat, |t| (0.0, if t < 2.0 { 90.0 } else { 0.0 }));
    assert!(r.steps >= 8 && r.slide < 0.02 && r.pace == "stand", "{r:?}");
}
