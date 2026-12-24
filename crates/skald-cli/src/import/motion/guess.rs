//! Was sonst in einem Rezept stünde, an der Aufnahme selbst erkennen: Läuft sie auf der Stelle, ist sie eine Runde,
//! und wohin schaut die Figur? Spielanimationen halten sich an Bräuche, an denen man sie erkennt.
use super::{
    fit::Placed,
    way::{Face, wrap},
};
use glam::{Quat, Vec3};
use skald_asset::motion::{RawTake, Skeleton, Spot};
use std::f32::consts::PI;

/// Wörter in Namen von Aufnahmen, in denen die Figur nur steht
pub const STANDS: [&str; 4] = ["idle", "stand", "breath", "wait"];

/// Läuft die Figur auf der Stelle? `go`: Tempo, das sich aus den Füßen am Boden ergibt
pub fn on_the_spot(p: &[Placed], go: Vec3, rate: f32) -> bool {
    let v = go.length();
    if v < 0.5 || p.len() < 4 {
        return false;
    }
    let away = p.iter().map(|q| (q.root - p[0].root).with_y(0.0).length()).fold(0.0, f32::max);
    // Ein Ausfallschritt hebt nur einen Fuß, wer geht, hebt beide
    let lifts = (0..2).all(|k| {
        let y = || p.iter().map(|q| q.ankle[k].y);
        y().fold(f32::MIN, f32::max) - y().fold(f32::MAX, f32::min) > 0.03
    });
    let back = p.windows(2).filter(|w| {
        let k = (w[0].ankle[1].y + w[1].ankle[1].y < w[0].ankle[0].y + w[1].ankle[0].y) as usize;
        (w[0].ankle[k] - w[1].ankle[k]).dot(go) * rate > 0.4 * v * v
    });
    away < 0.4 && lifts && back.count() * 2 > p.len()
}
/// Spielanimationen schauen nach +z der Datei, auch wenn sich die Hüfte beim Seitwärtsgehen verdreht. Wer sich in der
/// Aufnahme wendet oder ganz woandershin schaut, dessen Körper sagt, wo vorne ist. `body`: Weg nach dem Körper
pub fn face(body: &[Spot]) -> Face {
    let n = body.len() as f32;
    let mid = body.iter().map(|w| w.yaw).sum::<f32>() / n;
    let steady = body.iter().all(|w| (w.yaw - mid).abs() < 0.5);
    let turned = (body[body.len() - 1].yaw - body[0].yaw).abs() > 0.2;
    if steady && !turned && wrap(mid - PI).abs() < 0.87 { Face::File } else { Face::Body }
}
/// Gleicht das letzte Bild dem ersten, sodass es von vorne weitergehen kann? Ein Schlag, der in die Grundhaltung
/// zurückkehrt, gilt nicht als Runde: Nur wer dabei geht oder dem Namen nach steht
pub fn round(t: &RawTake, skel: &Skeleton) -> bool {
    let n = t.poses.len();
    if n < 8 || (n as f32) < 0.35 * t.rate {
        return false;
    }
    let place = |i: usize| {
        let mut v = vec![];
        skel.places(&t.poses[i], &mut v);
        v
    };
    let (a, b) = (place(0), place(n - 1));
    let far = a.iter().zip(&b).map(|(a, b)| a.1.distance(b.1)).sum::<f32>() / a.len() as f32;
    let go = |i: usize| t.way[i].to(t.way[i + 1]).pos * t.rate;
    let (first, last) = (go(0), go(n - 2));
    let walks = first.length() > 0.4 && first.distance(last) < 0.35 * first.length();
    // Manche Dateien lassen das doppelte letzte Bild weg, dann fehlt ein Schritt von einem Bild
    far < 0.04 + 0.25 * first.length() / t.rate && (walks || stands(&t.name))
}
pub fn stands(name: &str) -> bool {
    STANDS.iter().any(|w| name.contains(w))
}
/// Richtung einer Runde in Grad, 90 = links. Fast gerade wird genau gerade. `None`: Sie biegt ab oder bleibt stehen
pub fn heading(t: &RawTake) -> Option<f32> {
    let (first, last) = (t.way[0], t.way[t.way.len() - 1]);
    let lap = first.to(last);
    if lap.yaw.abs() > 0.14 || lap.pos.length() < 0.3 {
        return None;
    }
    let mid = t.way.iter().map(|w| w.yaw - first.yaw).sum::<f32>() / t.way.len() as f32;
    let v = Quat::from_rotation_y(-mid) * lap.pos;
    let is = (-v.x).atan2(-v.z).to_degrees();
    let near = (is / 45.0).round() * 45.0;
    Some(if (is - near).abs() < 12.0 { near } else { is })
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::motion::{BonePose, Human as H};
    fn placed(t: f32, step: f32, way: f32) -> Placed {
        // Ein Fuß geht unten zurück und oben vor, der andere eine halbe Runde später
        let foot = |p: f32| {
            let p = p.rem_euclid(1.0);
            let z = if p < 0.5 { 2.0 * p - 0.5 } else { 1.5 - 2.0 * p };
            Vec3::new(0.0, if p < 0.5 { 0.08 } else { 0.08 + 0.1 * (2.0 * PI * (p - 0.5)).sin() }, step * z)
        };
        let by = Vec3::NEG_Z * way * t;
        Placed {
            rot: [Quat::IDENTITY; H::COUNT],
            root: Vec3::Y + by,
            ankle: [foot(t) + by, foot(t + 0.5) + by],
            ..Default::default()
        }
    }
    #[test]
    fn a_treadmill_is_seen() {
        let of = |step: f32, way: f32| (0..60).map(|i| placed(i as f32 / 30.0, step, way)).collect::<Vec<_>>();
        let go = Vec3::NEG_Z * 1.4;
        assert!(on_the_spot(&of(0.7, 0.0), go, 30.0));
        assert!(!on_the_spot(&of(0.7, 1.4), go, 30.0), "it moves already");
        assert!(!on_the_spot(&of(0.0, 0.0), go, 30.0), "it only lifts its feet");
    }
    #[test]
    fn the_file_says_where_forward_is_unless_the_body_turns() {
        let of = |f: fn(f32) -> f32| (0..10).map(|i| Spot { pos: Vec3::ZERO, yaw: f(i as f32) }).collect::<Vec<_>>();
        assert_eq!(face(&of(|_| PI + 0.4)), Face::File);
        assert_eq!(face(&of(|_| 1.0)), Face::Body);
        assert_eq!(face(&of(|i| PI + 0.05 * i)), Face::Body);
    }
    #[test]
    fn rounds_are_seen_and_go_straight() {
        let s = Skeleton::human();
        let mut t = RawTake {
            name: "walk_left".into(),
            rate: 30.0,
            poses: vec![BonePose::rest(&s); 31],
            way: (0..31).map(|i| Spot { pos: Vec3::new(-0.05 * i as f32, 0.0, -0.004 * i as f32), yaw: 0.0 }).collect(),
            down: vec![[true; 2]; 31],
            ..Default::default()
        };
        assert!(round(&t, &s));
        assert_eq!(heading(&t), Some(90.0));
        t.way.fill(Spot::default());
        assert!(!round(&t, &s), "nothing says that it repeats");
        t.name = "idle".into();
        assert!(round(&t, &s));
        assert_eq!(heading(&t), None);
        t.poses[30].rot[H::ARM[0]] = Quat::from_rotation_x(1.5);
        assert!(!round(&t, &s));
    }
}
