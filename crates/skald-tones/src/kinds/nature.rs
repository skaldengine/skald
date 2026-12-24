//! Wetter, Wasser, Feuer und die Orte, an denen man steht. Alles Schleifen, das meiste mit den Klängen der Engine.
use super::beasts;
use crate::{
    buf::{Buf, bump, hit},
    kit::{Kit, times},
};
use skald_sound::dsp::Shape;

/// Ein endloser Klang der Engine, so lang wie nötig
fn flow(k: &mut Kit, what: &str, v: [f32; 4]) -> Buf {
    let secs = k.all();
    k.flow(what, v, secs)
}
/// Rauschen in einem Band, das weich an- und abschwillt
fn swell(k: &mut Kit, hz: f32, q: f32, gusts: f32) -> Buf {
    let secs = k.all();
    let gust = k.drift(secs, gusts);
    times(k.noise(secs).band(hz, q), &gust)
}
pub fn wind(k: &mut Kit) -> Buf {
    let mut o = flow(k, "wind", [0.55, 1.0, 0.3, 0.3]);
    let top = o.top();
    o.lay(0.0, 0.35 * top, swell(k, 260.0, 0.5, 0.5));
    o
}
pub fn trees(k: &mut Kit) -> Buf {
    let mut o = flow(k, "wind", [0.4, 0.9, 0.2, 0.2]);
    let top = o.top();
    // Laub: viele kleine Flächen, die aneinander reiben
    o.lay(0.0, 0.9 * top, swell(k, 3400.0, 0.4, 0.45));
    o.lay(0.0, 0.4 * top, swell(k, 6500.0, 0.5, 1.3));
    o
}
pub fn howl(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = flow(k, "wind", [0.7, 0.8, 0.4, 0.6]);
    let top = o.top();
    for (hz, q) in [(410.0, 24.0), (630.0, 30.0), (890.0, 26.0)] {
        let (gust, way) = (k.drift(secs, 0.4), k.drift(secs, 0.6));
        let at = move |t: f32| {
            let i = ((t * crate::buf::HZ) as usize).min(way.x.len() - 1);
            hz * (0.85 + 0.35 * way.x[i])
        };
        o.lay(0.0, 0.6 * top, times(k.noise(secs).sweep(Shape::Bandpass, q, at), &gust));
    }
    o
}
pub fn rain(k: &mut Kit) -> Buf {
    flow(k, "rain", [0.45, 1.0, 0.5, 0.3])
}
pub fn rain_heavy(k: &mut Kit) -> Buf {
    let mut o = flow(k, "rain", [0.95, 0.85, 0.7, 0.5]);
    let top = o.top();
    o.lay(0.0, 0.5 * top, swell(k, 900.0, 0.4, 0.7));
    o
}
/// Regen auf dem Dach, drinnen gehört
pub fn rain_roof(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = flow(k, "rain", [0.6, 0.7, 0.5, 0.5]).low(1500.0);
    let top = o.top();
    let drops = k.grains((secs * 55.0) as usize, secs, [240.0, 1100.0], [3.0, 11.0], |u| u);
    o.lay(0.0, 0.7 * top, drops);
    o
}
pub fn brook(k: &mut Kit) -> Buf {
    flow(k, "brook", [0.5, 1.0, 0.6, 0.4])
}
pub fn river(k: &mut Kit) -> Buf {
    let mut o = flow(k, "brook", [0.95, 0.6, 0.6, 0.6]);
    let top = o.top();
    o.lay(0.0, 0.7 * top, flow(k, "waterfall", [0.35, 0.8, 0.4, 0.4]));
    o
}
pub fn waterfall(k: &mut Kit) -> Buf {
    flow(k, "waterfall", [0.9, 0.8, 0.6, 0.5])
}
/// Brandung: Jede Welle rollt an, bricht und zieht sich zurück
pub fn sea(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    o.lay(0.0, 0.3, swell(k, 240.0, 0.4, 0.5));
    let waves = (k.secs / 7.0).round().max(1.0);
    let gap = k.secs / waves;
    for i in 0..waves as usize {
        let (at, g) = (gap * (i as f32 + k.rnd(0.0, 0.35)), k.rnd(0.65, 1.0));
        let b = k.noise(6.5).sweep(Shape::Lowpass, 0.6, |t| 350.0 + 4200.0 * bump(t, 2.3, 0.9));
        k.event(&mut o, at, g, b.env(|t| bump(t, 2.3, 0.95) + 0.35 * bump(t, 3.9, 1.0)));
        let foam = k.noise(6.0).band(5200.0, 0.5).env(|t| hit((t - 2.0).max(0.0), 0.5, 1.0));
        k.event(&mut o, at, 0.3 * g, foam);
    }
    o
}
pub fn fire(k: &mut Kit) -> Buf {
    flow(k, "fire", [0.45, 1.0, 0.6, 0.4])
}
pub fn fire_big(k: &mut Kit) -> Buf {
    let mut o = flow(k, "fire", [1.0, 0.7, 0.7, 0.8]);
    let top = o.top();
    o.lay(0.0, 0.8 * top, swell(k, 130.0, 0.5, 2.2));
    o.lay(0.0, 0.3 * top, swell(k, 900.0, 0.5, 3.0));
    o
}
/// Einzelne Tropfen
fn drops(k: &mut Kit, o: &mut Buf, every: f32, gain: f32) {
    let n = (k.secs / every).round().max(1.0) as usize;
    for i in 0..n {
        let at = (i as f32 + k.rnd(0.1, 0.9)) * every;
        let (hz, g) = (k.rnd(750.0, 2100.0), k.rnd(0.35, 1.0) * gain);
        let ping = k.tone(0.12, move |t| hz * (1.0 + 2.2 * t)).env(|t| hit(t, 0.001, 0.020));
        let at = at.min(k.secs - 0.01);
        k.event(o, at, g, ping);
        let echo = k.tone(0.2, move |t| hz * (1.0 + 2.0 * t)).low(1500.0).env(|t| hit(t, 0.004, 0.05));
        k.event(o, at + 0.13, 0.22 * g, echo);
    }
}
pub fn drip(k: &mut Kit) -> Buf {
    let mut o = k.still(k.all());
    drops(k, &mut o, 0.9, 1.0);
    o.lay(0.0, 0.02, swell(k, 300.0, 0.5, 0.5));
    o
}
pub fn cave(k: &mut Kit) -> Buf {
    let mut o = k.still(k.all());
    o.lay(0.0, 1.0, swell(k, 95.0, 0.7, 0.35));
    o.lay(0.0, 0.35, swell(k, 330.0, 3.0, 0.3));
    drops(k, &mut o, 2.4, 0.4);
    o
}
pub fn forest_day(k: &mut Kit) -> Buf {
    let mut o = trees(k);
    let top = o.top();
    let birds = beasts::birds(k);
    o.lay(0.0, 0.8 * top, birds);
    o
}
pub fn forest_night(k: &mut Kit) -> Buf {
    let mut o = trees(k);
    let top = o.top();
    let crickets = beasts::crickets(k);
    o.lay(0.0, 0.7 * top, crickets);
    for at in [0.22, 0.71] {
        let (call, at) = (beasts::owl(k), at * k.secs);
        k.event(&mut o, at, 0.5 * top, call.low(1200.0));
    }
    o
}
/// Zimmer: kaum etwas, aber nicht nichts
pub fn room(k: &mut Kit) -> Buf {
    let mut o = k.still(k.all());
    o.lay(0.0, 1.0, swell(k, 120.0, 0.4, 0.4));
    o.lay(0.0, 0.2, swell(k, 800.0, 0.4, 0.6));
    o
}
pub fn hall(k: &mut Kit) -> Buf {
    let mut o = room(k);
    let top = o.top();
    o.lay(0.0, 0.5 * top, swell(k, 210.0, 2.5, 0.3));
    o.lay(0.0, 0.3 * top, swell(k, 430.0, 3.5, 0.25));
    o
}
/// Raumschiff von innen
pub fn ship(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    o.lay(0.0, 1.0, k.noise(secs).low(170.0).peak(62.0, 2.0, 8.0));
    for (hz, g) in [(55.0, 0.6), (82.5, 0.3), (110.5, 0.25), (660.0, 0.03)] {
        let hz = k.even(hz);
        o.lay(0.0, g, k.tone(secs, |_| hz));
    }
    o.lay(0.0, 0.18, swell(k, 1900.0, 0.5, 0.5));
    o
}
pub fn underwater(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    o.lay(0.0, 1.0, swell(k, 150.0, 0.5, 0.6).low(420.0));
    let n = (secs * 5.0) as usize;
    o.lay(0.0, 0.4, k.bubbles(n, secs, [160.0, 900.0], |u| u).low(900.0));
    o
}
/// Straße und Leute weit weg
pub fn town(k: &mut Kit) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    o.lay(0.0, 1.0, swell(k, 180.0, 0.4, 0.5));
    // Gemurmel: Stimmen ohne Worte
    for _ in 0..14 {
        let (hz, says) = (k.rnd(95.0, 230.0), k.drift(secs, 5.0));
        let form = k.rnd(420.0, 900.0);
        let wobble = k.rnd(2.0, 4.0);
        let v = k.rough(secs, hz, move |t| hz * (1.0 + 0.08 * (t * wobble).sin()));
        o.lay(0.0, 0.16, times(v.band(form, 2.0), &says).low(1600.0));
    }
    o
}
