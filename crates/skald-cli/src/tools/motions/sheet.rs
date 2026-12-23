//! Ein Streifen je Aufnahme: Figuren von der Seite und von vorne, wann welcher Fuß steht, Tempo und der Weg von oben.
use super::canvas::{Canvas, Color};
use crate::tools::motions::Shown;
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Human as H, Spot};

pub const WIDTH: u32 = 1900;
pub const HEIGHT: u32 = 440;
/// Pixel je Meter
const SCALE: f32 = 88.0;
const INK: Color = [44, 46, 52];
const LEFT: Color = [32, 110, 200];
const RIGHT: Color = [214, 96, 30];
const LINE: Color = [196, 194, 188];

fn at(s: &Shown, t: f32) -> Vec<(Quat, Vec3)> {
    let (mut p, mut v) = (BonePose::default(), vec![]);
    s.take.sample(t, &mut p);
    s.skel.places(&p, &mut v);
    v
}
pub fn draw(c: &mut Canvas, y0: f32, s: &Shown, count: usize) {
    let take = &s.take;
    let len = take.len();
    let human = s.skel.len() == H::COUNT;
    c.text([8.0, y0 + 6.0], &s.label, 2, INK);
    let floor = y0 + 196.0;
    let front = floor + 160.0;
    let cell = (WIDTH as f32 - 300.0) / count as f32;
    c.line([0.0, floor], [WIDTH as f32 - 300.0, floor], 0.5, LINE);
    for i in 0..count {
        let t = len * i as f32 / count as f32;
        let (x, b) = (cell * (i as f32 + 0.5), at(s, t));
        let down = [0, 1].map(|k| human && take.down((t * take.rate).round() as usize, k));
        // Von rechts gesehen läuft die Figur nach rechts, von vorne kommt sie auf uns zu
        figure(c, s, &b, down, |p| [x - p.z * SCALE, floor - p.y * SCALE], 1.0);
        figure(c, s, &b, down, |p| [x - p.x * SCALE * 0.78, front - p.y * SCALE * 0.78], 0.8);
        c.text([x - 14.0, front + 6.0], &format!("{t:.2}"), 2, LINE.map(|v| v - 60));
    }
    if human {
        bars(c, s, front + 24.0);
    }
    above(c, s, [WIDTH as f32 - 150.0, y0 + HEIGHT as f32 * 0.5], human);
    let line = y0 + HEIGHT as f32 - 1.0;
    c.line([0.0, line], [WIDTH as f32, line], 0.5, LINE);
}
fn figure(c: &mut Canvas, s: &Shown, b: &[(Quat, Vec3)], down: [bool; 2], see: impl Fn(Vec3) -> [f32; 2], k: f32) {
    // Die ferne Seite zuerst
    let mut order: Vec<usize> = (1..b.len()).collect();
    order.sort_by_key(
        |i| if s.skel.names[*i].ends_with("_l") { 0 } else { 1 + s.skel.names[*i].ends_with("_r") as i32 },
    );
    for i in order {
        let n = &s.skel.names[i];
        let col = if n.ends_with("_l") {
            LEFT
        } else if n.ends_with("_r") {
            RIGHT
        } else {
            INK
        };
        c.line(see(b[s.skel.parent[i] as usize].1), see(b[i].1), 2.6 * k, col);
    }
    if b.len() != H::COUNT {
        return;
    }
    let (q, p) = b[H::HEAD];
    c.dot(see(p + q * Vec3::Y * 0.10), 9.0 * k, INK);
    c.line(see(p + q * Vec3::Y * 0.09), see(p + q * Vec3::new(0.0, 0.09, -0.15)), 1.6 * k, INK);
    for (k_, col) in [LEFT, RIGHT].into_iter().enumerate() {
        // Hand: wohin eine Klinge zeigen würde und wo der Daumen liegt
        let (q, p) = b[H::HAND[k_]];
        c.line(see(p), see(p + q * Vec3::NEG_Z * 0.16), 1.1 * k, col);
        if down[k_] {
            c.dot(see(b[H::TOE[k_]].1), 4.6 * k, [30, 160, 70]);
        }
    }
}
/// Balken: linker und rechter Fuß am Boden, darunter das Tempo
fn bars(c: &mut Canvas, s: &Shown, y: f32) {
    let (t, w) = (&s.take, WIDTH as f32 - 300.0);
    let x = |i: usize| w * i as f32 / (t.frames - 1) as f32;
    let mut top = 1.0f32;
    let v: Vec<f32> = (0..t.frames - 1).map(|i| t.spot(i).to(t.spot(i + 1)).pos.length() * t.rate).collect();
    v.iter().for_each(|v| top = top.max(*v));
    for i in 0..t.frames - 1 {
        for (k, col) in [LEFT, RIGHT].into_iter().enumerate() {
            if t.down(i, k) {
                let y = y + 9.0 * k as f32;
                c.rect([x(i), y], [x(i + 1).max(x(i) + 1.0), y + 7.0], col);
            }
        }
        if i > 0 {
            let h = |v: f32| y + 52.0 - 30.0 * v / top;
            c.line([x(i - 1), h(v[i - 1])], [x(i), h(v[i])], 0.8, INK);
        }
    }
    c.text([w + 6.0, y + 22.0], &format!("{top:.1} m/s"), 2, INK);
}
/// Der Weg von oben, vorne ist oben. Punkte: Ballen, die stehen
fn above(c: &mut Canvas, s: &Shown, mid: [f32; 2], human: bool) {
    let t = &s.take;
    let step = (t.frames / 900).max(1);
    let spots: Vec<(usize, Spot)> = (0..t.frames).step_by(step).map(|i| (i, t.spot(i))).collect();
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    spots.iter().for_each(|p| (lo, hi) = (lo.min(p.1.pos), hi.max(p.1.pos)));
    let size = (hi - lo).max_element().max(1.2);
    let k = 260.0 / (size + 0.6);
    let see = |p: Vec3| [mid[0] + (p.x - (lo.x + hi.x) * 0.5) * k, mid[1] + (p.z - (lo.z + hi.z) * 0.5) * k];
    for (i, w) in &spots {
        if human {
            let b = at(s, *i as f32 / t.rate);
            for (k, col) in [LEFT, RIGHT].into_iter().enumerate() {
                if t.down(*i, k) {
                    c.dot(see(w.pos + w.turn() * b[H::TOE[k]].1), 1.5, col);
                }
            }
        }
        c.dot(see(w.pos), 0.8, INK);
        if i % ((t.rate * 0.5) as usize).max(1) < step {
            c.line(see(w.pos), see(w.pos + w.turn() * Vec3::NEG_Z * (14.0 / k)), 0.8, [120, 120, 124]);
        }
    }
    c.text([mid[0] - 50.0, mid[1] + 180.0], &format!("{size:.1} m"), 2, INK);
}
