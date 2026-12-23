//! Zeitleiste einer Bewegung: Tempo als Kurve, Füße am Boden, Schläge, Animationen und die gewählten Augenblicke.
use super::{
    draw::{Color, rect, tag, text},
    track::{Moment, Track},
};
use crate::engine::Img;

/// Höhe mit zwei Füßen
const H: u32 = 150;
/// Zeile eines Fußes
const ROW: i32 = 14;
const WAY: Color = [90, 200, 255];
const JOINTS: Color = [255, 190, 80];
const FOOT: Color = [130, 220, 130];
const STRIKE: Color = [255, 80, 70];
const GREY: Color = [150, 150, 156];

/// Leiste in der Breite `w`. `span`: Länge in Bildern, damit zwei Bewegungen denselben Maßstab haben
pub fn lane(t: &Track, moments: &[Moment], w: u32, span: usize) -> Img {
    // Vier Füße brauchen mehr Platz, alles darunter rutscht nach
    let feet = t.feet.len().max(2) as i32;
    let more = (feet - 2) * ROW;
    let h = H + more as u32;
    let mut i = Img { w, h, px: [22u8, 22, 26, 255].repeat((w * h) as usize) };
    let (left, right) = (92, w as i32 - 12);
    let x = |f: usize| left + ((right - left) as f32 * f as f32 / span.max(1) as f32) as i32;
    let strike = 76 + feet * ROW;
    for (y, name, c) in [(12, "SPEED", WAY), (26, "JOINTS", JOINTS), (strike, "STRIKE", STRIKE)] {
        text(&mut i, 8, y, 2, name, c);
    }
    for (k, name) in t.feet.iter().enumerate() {
        // "back left" als "B LEFT": Links ist wenig Platz
        let short =
            name.split_once(' ').map_or(name.to_uppercase(), |(a, b)| format!("{} {b}", &a[..1]).to_uppercase());
        text(&mut i, 8, 76 + k as i32 * ROW, 2, &short, FOOT);
    }
    // Beide Kurven im selben Maß, der höchste Wert steht rechts oben
    let top = t.beats.iter().map(|b| b.speed.max(b.motion)).fold(0.5, f32::max);
    let y = |v: f32| 66 - (v / top * 56.0) as i32;
    rect(&mut i, [left, 67, right, 67], [60, 60, 66]);
    for (k, b) in t.beats.iter().enumerate() {
        let (a, z) = (x(k), x(k + 1).max(x(k) + 1));
        for (v, c) in [(b.motion, JOINTS), (b.speed, WAY)] {
            rect(&mut i, [a, y(v) - 1, z, y(v)], c);
        }
        let feet = b.feet.iter().enumerate().map(|(k, on)| (*on, 76 + k as i32 * ROW, FOOT));
        for (on, row, c) in feet.chain([(b.striking, strike, STRIKE)]) {
            if on {
                rect(&mut i, [a, row, z - 1, row + 9], c);
            }
        }
        if b.hit {
            rect(&mut i, [a, 8, z - 1, strike + 9], [255, 255, 255]);
        }
        if k > 0 && b.clip != t.beats[k - 1].clip || k == 0 {
            rect(&mut i, [a, 118 + more, a + 1, 128 + more], GREY);
            text(&mut i, a + 5, 118 + more, 2, &b.clip, GREY);
        }
    }
    // Sekunden unten, die Nummern der Bilder oben darauf
    let step = [6, 12, 30, 60, 120, 300].into_iter().find(|s| x(*s) - left > 50).unwrap_or(600);
    for f in (0..=span).step_by(step) {
        text(&mut i, x(f), 136 + more, 2, &format!("{:.1}", f as f32 / 60.0), GREY);
        rect(&mut i, [x(f), 130 + more, x(f), 134 + more], GREY);
    }
    for (n, m) in moments.iter().enumerate() {
        let a = x(m.frame as usize);
        rect(&mut i, [a, 0, a, 116 + more], [240, 240, 240]);
        tag(&mut i, a, 0, 2, &(n + 1).to_string(), [255, 220, 90]);
    }
    let peak = format!("{top:.1}");
    text(&mut i, left - 26, 40, 2, &peak, GREY);
    i
}
/// Bilder untereinander
pub fn stack(all: &[Img]) -> Img {
    let w = all.iter().map(|i| i.w).max().unwrap_or(1);
    let mut px = vec![];
    for i in all {
        for r in 0..i.h {
            let s = (r * i.w * 4) as usize;
            px.extend_from_slice(&i.px[s..s + (i.w * 4) as usize]);
            px.extend([16u8, 16, 18, 255].repeat((w - i.w) as usize));
        }
    }
    Img { w, h: px.len() as u32 / 4 / w, px }
}
