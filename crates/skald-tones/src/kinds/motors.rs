//! Maschinen, die laufen. Ihre Töne gehen in der Schleife genau auf. Autos, deren Drehzahl dem Spiel folgt, rechnet die
//! Engine selbst (`synth:engine_v8` und andere), diese hier sind für alles, was nur dasteht oder vorbeifährt.
use crate::{
    buf::{Buf, hit, sine},
    kit::{Kit, times},
};
use std::f32::consts::TAU;

/// Kolbenmotor: `turn` Arbeitsspiele je Sekunde mit `n` Zündungen, `rough`: wie ungleich sie sind, `body`: Rohr
fn pistons(k: &mut Kit, turn: f32, n: usize, rough: f32, body: [f32; 3], air: f32) -> Buf {
    let secs = k.all();
    let hz = k.even(turn);
    // Jede Zündung hat ihre Kraft und ihren Versatz, das macht den Klang aus
    let fire: Vec<[f32; 2]> = (0..n).map(|_| [k.rnd(1.0 - rough, 1.0), k.rnd(-0.12, 0.12) * rough]).collect();
    let pulse = move |p: f32| {
        let at = p * n as f32;
        let i = (at as usize).min(n - 1);
        let u = at - i as f32 - 0.15 - fire[i][1];
        let push = if u > 0.0 { (-u * 9.0).exp() * (u * 34.0).min(1.0) } else { 0.0 };
        fire[i][0] * push
    };
    let raw = k.wave(secs, |_| hz, pulse).high(20.0);
    let mut o = k.still(secs);
    o.lay(0.0, 1.0, raw.clone().low(body[0] * 1.6));
    for (i, f) in body.iter().enumerate() {
        o.lay(0.0, 0.8 / (1.0 + i as f32 * 0.6), raw.clone().band(*f, 1.6));
    }
    let mut o = o.drive(1.4);
    // Ansaugen im Takt der Zündungen
    let beat = k.wave(secs, |_| hz * n as f32, |p| 0.6 + 0.5 * sine(p));
    o.lay(0.0, air, times(k.noise(secs).band(1500.0, 0.5), &beat));
    o
}
pub fn engine(k: &mut Kit) -> Buf {
    pistons(k, 13.0, 4, 0.3, [110.0, 260.0, 640.0], 0.14)
}
pub fn truck(k: &mut Kit) -> Buf {
    let mut o = pistons(k, 6.0, 6, 0.55, [62.0, 170.0, 420.0], 0.10);
    // Diesel nagelt
    let hz = k.even(36.0);
    let secs = k.all();
    let knock = k.wave(secs, |_| hz, |p| (-p * 26.0).exp());
    o.lay(0.0, 0.25, times(k.noise(secs).band(2300.0, 1.0), &knock));
    o
}
pub fn sport(k: &mut Kit) -> Buf {
    pistons(k, 42.0, 8, 0.22, [330.0, 760.0, 1700.0], 0.12)
}
pub fn electric(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    for (hz, g) in [(172.0, 0.5), (344.0, 0.35), (1376.0, 0.22), (2064.0, 0.12), (2752.0, 0.10)] {
        let hz = k.even(hz);
        o.lay(0.0, g, k.tone(secs, |_| hz));
    }
    o.lay(0.0, 0.3, k.noise(secs).band(1100.0, 0.6));
    o
}
/// Blätter, die durch die Luft schlagen: `hz` je Sekunde
fn blades(k: &mut Kit, hz: f32, sharp: f32, band: f32) -> Buf {
    let (secs, hz) = (k.all(), k.even(hz));
    let chop = k.wave(secs, |_| hz, move |p| 0.15 + (0.5 + 0.5 * (p * TAU).cos()).powf(sharp));
    times(k.noise(secs).band(band, 0.5), &chop)
}
pub fn propeller(k: &mut Kit) -> Buf {
    let mut o = pistons(k, 21.0, 4, 0.25, [85.0, 230.0, 520.0], 0.08);
    let b = blades(k, 63.0, 3.0, 700.0);
    o.lay(0.0, 0.5, b);
    o
}
pub fn helicopter(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    o.lay(0.0, 1.0, blades(k, 11.0, 7.0, 160.0));
    o.lay(0.0, 0.5, blades(k, 11.0, 12.0, 900.0));
    let hz = k.even(1840.0);
    o.lay(0.0, 0.07, k.tone(secs, |_| hz));
    o.lay(0.0, 0.18, k.noise(secs).band(2600.0, 0.5));
    o
}
pub fn jet(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    let gust = k.drift(secs, 5.0);
    o.lay(0.0, 1.0, k.noise(secs).low(520.0).peak(140.0, 0.8, 6.0));
    o.lay(0.0, 0.5, times(k.noise(secs).band(2100.0, 0.4), &gust));
    for (hz, g) in [(2480.0, 0.10), (3720.0, 0.05)] {
        let hz = k.even(hz);
        o.lay(0.0, g, k.tone(secs, |_| hz));
    }
    o
}
/// Trafo, Kühlschrank, Neonröhre
pub fn hum(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    for (n, g) in [(1.0, 0.8), (2.0, 1.0), (3.0, 0.3), (4.0, 0.45), (6.0, 0.2), (10.0, 0.08), (14.0, 0.05)] {
        let hz = k.even(50.0 * n);
        o.lay(0.0, g, k.tone(secs, |_| hz));
    }
    o.lay(0.0, 0.08, k.noise(secs).band(3000.0, 0.5));
    o
}
pub fn fan(k: &mut Kit) -> Buf {
    let mut o = blades(k, 24.0, 1.2, 480.0);
    let hz = k.even(118.0);
    let (secs, top) = (k.all(), o.top());
    o.lay(0.0, 0.3 * top, k.wave(secs, |_| hz, |p| sine(p) + 0.4 * sine((2.0 * p).fract())));
    o
}
/// Räder und Zahnräder einer Werkhalle: ein Takt, der stampft
pub fn factory(k: &mut Kit) -> Buf {
    let mut o = k.still(k.all());
    let beats = (k.secs / 0.75).round().max(1.0);
    let gap = k.secs / beats;
    for i in 0..beats as usize {
        let at = i as f32 * gap;
        let blow = k.thump(58.0, 0.08);
        k.event(&mut o, at, 1.0, blow);
        let clank = k.strike("metal", 0.7, 0.7, 0.0, 0.7).env(|t| (-t / 0.09).exp());
        k.event(&mut o, at + gap * 0.5, 0.45, clank);
        let steam = k.noise(0.3).band(4200.0, 0.6).env(|t| hit(t, 0.02, 0.07));
        k.event(&mut o, at + gap * 0.62, 0.3, steam);
    }
    let bed = hum(k);
    o.lay(0.0, 0.3, bed);
    o
}
