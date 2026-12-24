//! Hiebe durch die Luft und was sie treffen.
use crate::{
    buf::{Buf, bump, hit, hold},
    kit::Kit,
};
use skald_sound::dsp::Shape;

/// Luft, die ein Schlag verdrängt: `lo` bis `hi` Hz, am lautesten in der Mitte
fn air(k: &mut Kit, secs: f32, lo: f32, hi: f32, whistle: f32) -> Buf {
    let mut o = k.still(secs);
    let mid = secs * k.rnd(0.42, 0.55);
    let arc = move |t: f32| bump(t, mid, secs * 0.24);
    let body = k.noise(secs).sweep(Shape::Bandpass, 1.3, |t| lo + (hi - lo) * arc(t));
    o.lay(0.0, 1.0, body.env(|t| arc(t).powf(1.4)));
    // Die Schneide pfeift, eine stumpfe Waffe rauscht nur
    let edge = k.noise(secs).sweep(Shape::Bandpass, 7.0, |t| 2.1 * (lo + (hi - lo) * arc(t)));
    o.lay(0.0, whistle * (0.4 + 1.2 * k.hard), edge.env(|t| arc(t).powi(2)));
    o.lay(0.0, 0.35, k.noise(secs).band(lo * 0.45, 0.8).env(arc));
    let end = secs * 0.98;
    o.env(|t| hold(t, 0.01, 0.05, end))
}
pub fn swing(k: &mut Kit) -> Buf {
    air(k, 0.32, 420.0, 2300.0, 0.35)
}
pub fn swing_heavy(k: &mut Kit) -> Buf {
    air(k, 0.55, 170.0, 950.0, 0.12)
}
pub fn swing_stick(k: &mut Kit) -> Buf {
    air(k, 0.26, 300.0, 1300.0, 0.1)
}
/// Peitsche: Zischen, dann der Knall der Spitze
pub fn whip(k: &mut Kit) -> Buf {
    let mut o = air(k, 0.34, 500.0, 3600.0, 0.3);
    o.lay(0.23, 1.6, k.slap(4200.0, 0.5, 0.006));
    o.lay(0.231, 0.6, k.noise(0.2).band(1500.0, 0.6).env(|t| hit(t, 0.0005, 0.03)));
    o
}
/// Bogen: Die Sehne schlägt an, der Pfeil geht davon
pub fn bow(k: &mut Kit) -> Buf {
    let mut o = k.still(0.6);
    let string = k.near(148.0, 0.05);
    let pluck = k.slap(900.0, 0.6, 0.004);
    o.lay(0.0, 0.9, k.ring(pluck, string, 0.06, 0.4, &[1.0, 2.01, 3.03, 4.06, 5.1, 7.2]));
    o.lay(0.0, 0.5, k.strike("wood", 0.5, 1.3, 0.2, 0.5));
    let fly = k.noise(0.4).sweep(Shape::Bandpass, 2.2, |t| 3400.0 - 3600.0 * t);
    o.lay(0.012, 0.5, fly.env(|t| hit(t, 0.02, 0.09)));
    o
}
/// Schwert aus der Scheide: Schaben, das heller wird, am Ende klingt die Klinge
pub fn draw(k: &mut Kit) -> Buf {
    let mut o = k.still(1.0);
    let rough = k.drift(0.42, 70.0);
    let scrape = k.noise(0.42).sweep(Shape::Bandpass, 2.4, |t| 2300.0 + 6500.0 * t);
    o.lay(0.0, 0.7, crate::kit::times(scrape, &rough).env(|t| hold(t, 0.05, 0.05, 0.42)));
    let tick = k.slap(5000.0, 0.7, 0.003);
    o.lay(0.36, 0.55, k.ring(tick, 2150.0, 0.22, 0.5, BLADE));
    o
}
/// Eigentöne eines freien Stabs, leicht verstimmt
const BLADE: &[f32] = &[1.0, 1.31, 1.83, 2.24, 2.76, 3.48, 4.33, 5.4, 6.3];

/// Klinge auf Klinge
pub fn clash(k: &mut Kit) -> Buf {
    let mut o = k.still(1.1);
    for (at, loud, base) in [(0.0, 1.0, 1750.0), (0.004, 0.7, 2320.0)] {
        let (base, tick) = (k.near(base, 0.12), k.slap(4500.0, 0.5, 0.002));
        o.lay(at, loud, k.ring(tick, base, 0.19, 0.45, BLADE));
    }
    o.lay(0.0, 0.8, k.slap(5200.0, 0.4, 0.004));
    o.lay(0.0, 0.35, k.thump(190.0, 0.02));
    // Die Schneiden rutschen aneinander ab
    o.lay(0.02, 0.18, k.noise(0.25).band(6200.0, 1.6).env(|t| hit(t, 0.02, 0.05)));
    o
}
/// Schild hält stand
pub fn block(k: &mut Kit) -> Buf {
    let mut o = k.still(0.7);
    o.lay(0.0, 1.0, k.strike("wood", 0.9, 0.6, 0.55, 0.6));
    o.lay(0.0, 0.7, k.thump(105.0, 0.045));
    let tick = k.slap(3000.0, 0.6, 0.003);
    o.lay(0.001, 0.45, k.ring(tick, 940.0, 0.11, 0.5, BLADE));
    o
}
pub fn punch(k: &mut Kit) -> Buf {
    let mut o = k.still(0.28);
    o.lay(0.0, 1.0, k.thump(98.0, 0.035));
    o.lay(0.0, 0.75, k.slap(1250.0, 0.6, 0.011));
    o.lay(0.004, 0.25, k.slap(3200.0, 0.8, 0.006));
    o
}
/// Klinge in Fleisch: dumpf, dann nass
pub fn flesh(k: &mut Kit) -> Buf {
    let mut o = k.still(0.45);
    o.lay(0.0, 0.9, k.thump(88.0, 0.045));
    o.lay(0.0, 0.7, k.slap(1700.0, 0.6, 0.012));
    let cut = k.noise(0.2).sweep(Shape::Bandpass, 1.4, |t| 3600.0 - 9000.0 * t);
    o.lay(0.004, 0.45, cut.env(|t| hit(t, 0.008, 0.035)));
    o.lay(0.02, 0.4, k.bubbles(16, 0.2, [350.0, 1500.0], |u| u * u));
    o
}
pub fn wood(k: &mut Kit) -> Buf {
    let mut o = k.still(0.5);
    let tone = k.near(0.9, 0.12);
    o.lay(0.0, 1.0, k.strike("wood", 1.0, tone, 0.7, 0.75));
    o.lay(0.0, 0.5, k.thump(130.0, 0.03));
    o.lay(0.0, 0.5, k.slap(2300.0, 0.6, 0.005));
    o.lay(0.01, 0.2, k.grains(14, 0.2, [1500.0, 5000.0], [1.0, 5.0], |u| u * u));
    o
}
pub fn stone(k: &mut Kit) -> Buf {
    let mut o = k.still(0.5);
    let tone = k.near(1.1, 0.15);
    o.lay(0.0, 1.0, k.strike("stone", 1.0, tone, 0.6, 0.9));
    o.lay(0.0, 0.7, k.slap(3600.0, 0.5, 0.004));
    o.lay(0.0, 0.35, k.thump(120.0, 0.02));
    // Splitter fallen
    o.lay(0.05, 0.25, k.grains(24, 0.4, [2000.0, 7000.0], [1.0, 4.0], |u| u));
    o
}
pub fn metal(k: &mut Kit) -> Buf {
    let mut o = k.still(1.2);
    let tone = k.near(1.0, 0.15);
    o.lay(0.0, 1.0, k.strike("metal", 1.0, tone, 0.1, 0.85));
    o.lay(0.0, 0.6, k.slap(4600.0, 0.5, 0.003));
    o.lay(0.0, 0.3, k.thump(160.0, 0.02));
    o.env(|t| 1.0 - (t / 1.2).clamp(0.0, 1.0))
}
/// Rüstung: Blech und Ringe
pub fn armour(k: &mut Kit) -> Buf {
    let mut o = k.still(0.6);
    o.lay(0.0, 0.9, k.strike("metal", 0.9, 0.55, 0.0, 0.6).env(|t| (-t / 0.09).exp()));
    o.lay(0.0, 0.7, k.thump(110.0, 0.035));
    o.lay(0.0, 0.5, k.slap(2800.0, 0.6, 0.006));
    o.lay(0.01, 0.4, k.flow("armour", [1.0, 1.0, 1.0, 0.4], 0.45).env(|t| hit(t, 0.01, 0.12)));
    o
}
pub fn glass(k: &mut Kit) -> Buf {
    let mut o = k.still(0.8);
    let tone = k.near(1.0, 0.15);
    o.lay(0.0, 1.0, k.strike("glass", 0.8, tone, 0.4, 0.9));
    o.lay(0.0, 0.4, k.slap(6000.0, 0.6, 0.002));
    o
}
pub fn leather(k: &mut Kit) -> Buf {
    let mut o = k.still(0.3);
    o.lay(0.0, 0.8, k.thump(115.0, 0.03));
    o.lay(0.0, 0.9, k.slap(950.0, 0.7, 0.014));
    o.lay(0.0, 0.25, k.flow("cloth", [1.0, 0.8, 0.5, 0.8], 0.2).env(|t| hit(t, 0.005, 0.04)));
    o
}
pub fn earth(k: &mut Kit) -> Buf {
    let mut o = k.still(0.5);
    o.lay(0.0, 1.0, k.thump(74.0, 0.05));
    o.lay(0.0, 0.5, k.slap(600.0, 0.6, 0.015));
    o.lay(0.02, 0.4, k.grains(46, 0.42, [900.0, 4500.0], [1.0, 6.0], |u| u * u));
    o
}
pub fn water(k: &mut Kit) -> Buf {
    let mut o = k.still(0.8);
    o.lay(0.0, 0.6, k.thump(92.0, 0.03));
    let b = k.noise(0.6).sweep(Shape::Bandpass, 0.6, |t| 3200.0 * (-t * 5.0).exp() + 800.0);
    o.lay(0.0, 1.0, b.env(|t| hit(t, 0.005, 0.07)));
    o.lay(0.05, 0.6, k.bubbles(26, 0.5, [350.0, 2400.0], |u| u * u));
    o
}
pub fn bone(k: &mut Kit) -> Buf {
    let mut o = k.still(0.35);
    o.lay(0.0, 0.7, k.thump(120.0, 0.025));
    for at in [0.0, 0.012, 0.027] {
        let (tone, loud) = (k.rnd(2.2, 3.4), k.rnd(0.4, 1.0));
        o.lay(at, loud, k.strike("wood", 0.7, tone, 0.0, 1.0));
    }
    o
}
