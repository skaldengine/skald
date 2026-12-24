//! Tiere: Vögel, Grillen, Frösche, Eule, Wolf und was brüllt. Stimmen sind ein Sägezahn mit Formanten.
use crate::{
    buf::{Buf, bump, hit, hold},
    kit::{Kit, times},
};

/// Stimme: `mid` Hz mal `way(t)`, `form`: Formanten mit Höhe und Stärke, `breath`: Luft dazu
fn voice(k: &mut Kit, secs: f32, mid: f32, form: &[[f32; 2]], breath: f32, way: impl Fn(f32) -> f32) -> Buf {
    let mut raw = k.rough(secs, mid, |t| mid * way(t));
    raw.lay(0.0, breath, k.noise(secs));
    let mut o = k.still(secs);
    for [hz, g] in form {
        o.lay(0.0, *g, raw.clone().band(*hz, 3.5));
    }
    o
}
/// Eine Silbe: von `a` nach `b` Hz, mit Triller
fn chirp(k: &mut Kit, secs: f32, a: f32, b: f32, trill: [f32; 2]) -> Buf {
    let way = move |t: f32| {
        let u = (t / secs).min(1.0);
        a * (b / a).powf(u) * (1.0 + trill[1] * (t * trill[0] * std::f32::consts::TAU).sin())
    };
    let mut o = k.tone(secs, way);
    o.lay(0.0, 0.08, k.tone(secs, move |t| 2.0 * way(t)));
    o.env(move |t| hold(t, secs * 0.2, secs * 0.45, secs))
}
/// Eine Strophe: ein bis drei Motive, mehrfach wiederholt
pub fn bird(k: &mut Kit) -> Buf {
    let (base, n) = (k.rnd(2600.0, 4800.0), k.rnd(2.0, 4.99) as usize);
    let parts: Vec<[f32; 5]> = (0..n)
        .map(|_| {
            let (a, b) = (base * k.rnd(0.75, 1.35), base * k.rnd(0.75, 1.35));
            let trill = if k.rnd(0.0, 1.0) > 0.6 { k.rnd(0.03, 0.09) } else { 0.0 };
            [a, b, k.rnd(0.035, 0.13), k.rnd(25.0, 60.0), trill]
        })
        .collect();
    let mut o = k.still(0.2);
    let mut at = 0.0;
    for p in parts {
        for _ in 0..k.rnd(1.0, 4.99) as usize {
            let g = k.rnd(0.6, 1.0);
            o.lay(at, g, chirp(k, p[2], p[0], p[1], [p[3], p[4]]));
            at += p[2] + k.rnd(0.02, 0.05);
        }
        at += k.rnd(0.02, 0.09);
    }
    o
}
/// Viele Vögel, nahe und ferne
pub fn birds(k: &mut Kit) -> Buf {
    let mut o = k.still(k.all());
    let n = (k.secs * 0.9).max(2.0) as usize;
    for i in 0..n {
        let at = (i as f32 + k.rnd(0.0, 1.0)) / n as f32 * k.secs;
        let far = k.rnd(0.0, 1.0);
        let song = bird(k).low(9500.0 - 6000.0 * far);
        k.event(&mut o, at.min(k.secs - 0.01), 1.0 - 0.85 * far, song);
    }
    o
}
pub fn crow(k: &mut Kit) -> Buf {
    let mut o = k.still(1.3);
    let hz = k.near(430.0, 0.12);
    for i in 0..k.rnd(2.0, 3.99) as usize {
        let form = [[1150.0, 1.0], [1750.0, 0.8], [3100.0, 0.3]];
        let way = |t: f32| (1.0 + 0.25 * bump(t, 0.07, 0.06)) * (1.0 - 0.5 * t) * (1.0 + 0.09 * (t * 430.0).sin());
        let caw = voice(k, 0.27, hz, &form, 0.5, way).drive(1.8);
        o.lay(0.42 * i as f32, 1.0 - 0.15 * i as f32, caw.env(|t| hold(t, 0.03, 0.12, 0.27)));
    }
    o
}
pub fn owl(k: &mut Kit) -> Buf {
    let mut o = k.still(2.6);
    let hz = k.near(390.0, 0.08);
    for (at, d, g) in [(0.0, 0.42, 0.8), (0.75, 0.13, 0.5), (0.98, 0.9, 1.0)] {
        let way = move |t: f32| hz * (0.93 + 0.09 * bump(t, d * 0.4, d * 0.35)) * (1.0 + 0.012 * (t * 38.0).sin());
        let mut hoo = k.tone(d, way);
        hoo.lay(0.0, 0.12, k.tone(d, move |t| 2.0 * way(t)));
        hoo.lay(0.0, 0.05, k.noise(d).band(700.0, 1.0));
        o.lay(at, g, hoo.env(move |t| hold(t, 0.06, d * 0.4, d)));
    }
    o
}
/// Zirpen: Jede Grille hat ihren Takt, und er geht in der Schleife auf
pub fn crickets(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    for i in 0..7 {
        let (hz, beat) = (k.rnd(3900.0, 5200.0), k.rnd(1.3, 2.6));
        let (hz, beat, rasp) = (k.even(hz), k.even(beat), k.near(33.0, 0.12));
        let (at, on) = (k.rnd(0.0, 1.0), k.rnd(0.28, 0.45));
        // Drei, vier Schläge der Flügel, dann Pause
        let gate = k.wave(
            secs,
            |_| beat,
            move |p| {
                let p = (p + at).fract() / on;
                if p < 1.0 { (p * std::f32::consts::PI).sin().max(0.0).sqrt() } else { 0.0 }
            },
        );
        let rasp = k.even(rasp);
        let wing = k.wave(secs, |_| rasp, |p| (p * std::f32::consts::PI).sin().powi(2));
        let tone = times(times(k.tone(secs, |_| hz), &gate), &wing);
        o.lay(0.0, 1.0 / (1.0 + i as f32 * 0.55), tone);
    }
    o
}
pub fn cicadas(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    for hz in [4700.0, 6100.0, 7600.0] {
        let (rate, swell) = (k.rnd(85.0, 130.0), k.drift(secs, 0.5));
        let rate = k.even(rate);
        let buzz = k.wave(secs, |_| rate, |p| (-p * 5.0).exp());
        let raw = times(k.noise(secs).band(hz, 5.0), &buzz);
        let mut swell = swell;
        swell.x.iter_mut().for_each(|x| *x = 0.35 + 0.65 * *x);
        o.lay(0.0, 0.8, times(raw, &swell));
    }
    o
}
pub fn frogs(k: &mut Kit) -> Buf {
    let mut o = k.still(k.all());
    for i in 0..6 {
        let (hz, g) = (k.rnd(480.0, 1250.0), 1.0 / (1.0 + i as f32 * 0.4));
        let gap = k.secs / (k.secs / k.rnd(0.9, 2.4)).round().max(1.0);
        let mut at = k.rnd(0.0, gap);
        while at < k.secs {
            let rate = k.rnd(38.0, 60.0);
            let way = move |t: f32| hz * (1.0 + 0.6 * t);
            let croak = k.rough(0.24, hz, way).band(hz * 1.7, 2.5);
            let beat = k.wave(0.24, |_| rate, |p| (-p * 4.0).exp());
            let croak = times(croak, &beat).env(|t| hold(t, 0.03, 0.08, 0.24));
            k.event(&mut o, at, g, croak);
            at += gap;
        }
    }
    o
}
pub fn wolf(k: &mut Kit) -> Buf {
    let d = 3.4;
    let hz = k.near(520.0, 0.08);
    let shake = k.rnd(4.5, 6.0);
    let way = move |t: f32| {
        let rise = 0.55 + 0.45 * hold(t, 0.55, 1.5, d + 0.4);
        rise * (1.0 + 0.012 * (t * shake * std::f32::consts::TAU).sin() * (t / d))
    };
    let mut o = k.still(d);
    o.lay(0.0, 0.7, voice(k, d, hz, &[[560.0, 1.0], [1100.0, 0.45], [2300.0, 0.08]], 0.04, way));
    o.lay(0.0, 0.8, k.tone(d, move |t| hz * way(t)));
    o.env(move |t| hold(t, 0.3, 1.1, d))
}
pub fn gull(k: &mut Kit) -> Buf {
    let mut o = k.still(1.6);
    let hz = k.near(1050.0, 0.1);
    for i in 0..k.rnd(3.0, 5.99) as usize {
        let d = 0.26 - 0.02 * i as f32;
        let way = move |t: f32| 0.8 + 0.55 * bump(t, d * 0.35, d * 0.3);
        let cry = voice(k, d, hz, &[[1900.0, 1.0], [3000.0, 0.6], [4800.0, 0.2]], 0.15, way);
        o.lay(0.3 * i as f32, 1.0 - 0.13 * i as f32, cry.env(move |t| hold(t, 0.04, d * 0.5, d)));
    }
    o
}
pub fn dog(k: &mut Kit) -> Buf {
    let mut o = k.still(0.75);
    let hz = k.near(330.0, 0.12);
    for (at, g) in [(0.0, 0.9), (0.34, 1.0)] {
        let way = |t: f32| 0.75 + 0.8 * bump(t, 0.045, 0.05);
        let bark = voice(k, 0.2, hz, &[[720.0, 1.0], [1350.0, 0.8], [2600.0, 0.3]], 0.5, way).drive(2.2);
        o.lay(at, g, bark.env(|t| hit(t, 0.012, 0.055)));
        o.lay(at, 0.4 * g, k.thump(150.0, 0.03));
    }
    o
}
/// Ein großes Tier brüllt
pub fn roar(k: &mut Kit) -> Buf {
    let d = 2.1;
    let hz = k.near(82.0, 0.08);
    let shake = k.drift(d, 28.0);
    let way = move |t: f32| {
        let i = ((t * crate::buf::HZ) as usize).min(shake.x.len() - 1);
        (0.7 + 0.6 * bump(t, 0.5, 0.6)) * (0.8 + 0.4 * shake.x[i])
    };
    let form = [[260.0, 1.0], [620.0, 0.8], [1150.0, 0.5], [2400.0, 0.25]];
    let mut o = voice(k, d, hz, &form, 0.9, way).drive(2.6);
    let rattle = k.drift(d, 60.0);
    o.lay(0.0, 0.45, times(k.noise(d).band(900.0, 0.6), &rattle));
    o.env(move |t| hold(t, 0.16, 1.1, d))
}
pub fn growl(k: &mut Kit) -> Buf {
    let d = 1.5;
    let hz = k.near(64.0, 0.1);
    let beat = k.near(27.0, 0.1);
    let form = [[230.0, 1.0], [540.0, 0.6], [1300.0, 0.2]];
    let o = voice(k, d, hz, &form, 0.6, |t| 1.0 + 0.12 * (t * 7.0).sin());
    let teeth = k.wave(d, |_| beat, |p| 0.35 + (-p * 3.5).exp());
    times(o, &teeth).drive(1.8).env(move |t| hold(t, 0.2, 0.6, d))
}
/// Schleimiges, das hüpft oder stirbt
pub fn slime(k: &mut Kit) -> Buf {
    let mut o = k.still(0.6);
    let hz = k.near(210.0, 0.15);
    o.lay(0.0, 0.8, k.tone(0.3, move |t| hz * (0.6 + 4.0 * t)).env(|t| hit(t, 0.02, 0.07)));
    o.lay(0.0, 1.0, k.bubbles(24, 0.4, [260.0, 1500.0], |u| u));
    o.lay(0.0, 0.4, k.noise(0.3).band(900.0, 0.8).env(|t| hit(t, 0.01, 0.05)));
    o
}
