//! Der Reifen: Kraft aus Schlupf und Schräglauf zusammen, nach Last, Belag, Nässe, Wärme und Abrieb.
//!
//! Beide Schlupfe werden auf ihren besten Wert bezogen und zu einer Größe `rho` verbunden (Pacejkas
//! Ähnlichkeitsverfahren). Eine Magic Formula gibt dazu den Anteil der Haftung: steil bis `rho` = 1, danach fällt er bis
//! `slide`. Die Verformung des Reifens baut sich erst mit dem Weg auf, deshalb hält er auch im Stand ein Auto am Hang.
mod heat;

pub use heat::{Heat, Work};

use crate::{desc::TyreDesc, surface::Surface};
use glam::Vec2;
use std::f32::consts::{FRAC_2_PI, FRAC_PI_2};

/// Verlauf der Haftung über `rho`, größter Wert 1 bei 1
#[derive(Clone, Copy, Debug)]
struct Curve {
    b: f32,
    c: f32,
    e: f32,
}
impl Curve {
    fn new(slide: f32, stiff: f32) -> Self {
        let c = 2.0 - FRAC_2_PI * slide.clamp(0.05, 0.99).asin();
        let b = stiff / c;
        let e = (b - (FRAC_PI_2 / c).tan()) / (b - b.atan());
        Self { b, c, e }
    }
    fn at(&self, x: f32) -> f32 {
        let k = self.b * x;
        (self.c * (k - self.e * (k - k.atan())).atan()).sin()
    }
}

/// Ein Reifen in seiner Größe, bereit zum Rechnen
#[derive(Clone, Debug)]
pub struct Tyre {
    pub desc: TyreDesc,
    hard: Curve,
    soft: Curve,
    /// Übliche Last, N
    load: f32,
    /// Weg, über den er sich verformt: längs, quer
    pub relax: Vec2,
    peak: Vec2,
}
/// Woran die Haftung gerade hängt
#[derive(Clone, Copy, Debug)]
pub struct Patch<'a> {
    pub load: f32,
    pub surface: &'a Surface,
    pub wet: f32,
    /// Sturz zum Boden im Bogenmaß, positiv: oben nach rechts geneigt
    pub camber: f32,
    pub speed: f32,
    /// Hilfen, Wärme, Abrieb
    pub extra: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Force {
    /// Nach vorn und nach rechts, N
    pub f: Vec2,
    /// Schlupf bezogen auf den besten: ab 1 rutscht er
    pub rho: f32,
    /// Größte Kraft an dieser Stelle
    pub most: f32,
    /// Rückstellmoment um die Hochachse, Nm
    pub align: f32,
    /// Kraft je Schlupf längs, für die Kopplung mit dem Rad
    pub stiff: f32,
}

impl Tyre {
    pub fn new(desc: &TyreDesc, radius: f32, load: f32) -> Self {
        Self {
            hard: Curve::new(desc.slide, desc.stiff),
            soft: Curve::new((desc.slide + 0.14).min(0.97), desc.stiff * 0.8),
            load,
            relax: Vec2::new(radius * 0.4, radius * 1.1),
            peak: Vec2::new(desc.peak[1], desc.peak[0].to_radians().tan()),
            desc: desc.clone(),
        }
    }
    /// Bester Schlupf und Schräglauf (Tangens) auf diesem Belag
    pub fn best(&self, s: &Surface) -> Vec2 {
        self.peak * (1.0 + 1.1 * s.loose)
    }
    /// Reibung ohne Rücksicht auf die Richtung
    pub fn grip(&self, p: &Patch) -> f32 {
        let (d, s) = (&self.desc, p.surface);
        let heavy =
            1.0 - d.load * (p.load / self.load - 1.0).clamp(-1.0, 3.0) * if p.load > self.load { 1.0 } else { 0.7 };
        let base = s.grip * (1.0 + (d.loose - 1.0) * s.loose);
        let damp = p.wet.min(1.0);
        let wet = 1.0 + (d.wet * (1.0 - s.slick) - 1.0) * damp * (1.0 - 0.6 * s.loose);
        let float = 1.0 - self.float(p.wet, p.speed);
        d.grip * heavy.max(0.4) * base * wet * float * p.extra
    }
    /// Aufschwimmen: stehendes Wasser trägt den Reifen, je schneller und je breiter, desto früher. Anteil der Haftung,
    /// der dabei fehlt
    pub fn float(&self, wet: f32, speed: f32) -> f32 {
        let deep = (wet - 1.0).max(0.0);
        if deep <= 0.0 {
            return 0.0;
        }
        0.85 * crate::smooth(17.0, 38.0, speed * (deep * 0.35).min(1.2) * (1.35 - self.desc.wet * 0.7))
    }
    /// `slip`: (Rad schneller als die Straße, Tangens des Winkels), positiv heißt Kraft nach vorn und nach rechts
    pub fn force(&self, slip: Vec2, p: &Patch) -> Force {
        if p.load <= 0.0 {
            return Force::default();
        }
        let best = self.best(p.surface);
        // Sturz schiebt den Reifen zur Seite, in die er sich neigt; zu viel davon kostet Aufstandsfläche
        let lean = p.camber.clamp(-0.35, 0.35) * (1.0 - self.desc.round);
        let q = Vec2::new(slip.x, slip.y + lean * 0.16) / best;
        let rho = q.length();
        let mu = self.grip(p);
        let most = mu * p.load;
        let share = |x: f32| {
            let l = p.surface.loose;
            if l <= 0.0 { self.hard.at(x) } else { self.hard.at(x) * (1.0 - l) + self.soft.at(x) * l }
        };
        // Bei kleinem Schlupf ist die Kraft proportional, ohne durch 0 zu teilen
        let k = if rho > 1e-3 { share(rho) / rho } else { self.hard.b * self.hard.c };
        // Der Rand auf der falschen Seite trägt zu viel: dieser Sturz kostet
        let wrong = lean + q.y.clamp(-1.0, 1.0) * -0.045;
        let flat = 1.0 - (wrong * wrong * 9.0).min(0.25) * (1.0 - self.desc.round);
        let f = Vec2::new(q.x, q.y * 0.98 * flat) * (k * most);
        let trail = self.relax.y * 0.11 * (p.load / self.load).sqrt() * (1.0 - rho * 0.9).clamp(-0.06, 1.0);
        Force { f, rho, most, align: -f.y * trail, stiff: k * most / best.x }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{desc::TYRES, surface::Surfaces};
    fn patch(s: &Surface, load: f32, wet: f32) -> Patch<'_> {
        Patch { load, surface: s, wet, camber: 0.0, speed: 20.0, extra: 1.0 }
    }
    #[test]
    fn every_tyre_peaks_where_it_says() {
        let all = Surfaces::default();
        for n in TYRES {
            let d = TyreDesc::find(n, &|_| None).unwrap();
            let t = Tyre::new(&d, 0.33, 4000.0);
            let p = patch(all.get(0), 4000.0, 0.0);
            let f = |x: f32| t.force(Vec2::new(x * d.peak[1], 0.0), &p).f.x;
            let top = (1..400).map(|k| k as f32 * 0.02).max_by(|a, b| f(*a).total_cmp(&f(*b))).unwrap();
            assert!((top - 1.0).abs() < 0.05, "{n}: best at {top}");
            assert!((f(1.0) / 4000.0 - d.grip).abs() < 0.01 * d.grip, "{n}");
            assert!((f(40.0) / f(1.0) - d.slide).abs() < 0.06, "{n}: slides at {}", f(40.0) / f(1.0));
        }
    }
    #[test]
    fn braking_costs_cornering() {
        let (all, d) = (Surfaces::default(), TyreDesc::find("sport", &|_| None).unwrap());
        let t = Tyre::new(&d, 0.33, 4000.0);
        let p = patch(all.get(0), 4000.0, 0.0);
        let side = t.force(Vec2::new(0.0, 0.1), &p).f.y;
        let both = t.force(Vec2::new(-0.1, 0.1), &p).f;
        assert!(both.y < side * 0.85 && both.x < 0.0 && both.length() < side.max(p.load * d.grip) * 1.02);
    }
    #[test]
    fn heavy_wet_and_loose() {
        let (all, road) = (Surfaces::default(), TyreDesc::find("road", &|_| None).unwrap());
        let (t, rally) = (Tyre::new(&road, 0.33, 4000.0), TyreDesc::find("gravel", &|_| None).unwrap());
        let g = |t: &Tyre, n: &str, load, wet| t.grip(&patch(all.get(all.find(n).unwrap()), load, wet));
        assert!(g(&t, "asphalt", 8000.0, 0.0) < g(&t, "asphalt", 4000.0, 0.0));
        assert!(g(&t, "asphalt", 4000.0, 1.0) < 0.8 * g(&t, "asphalt", 4000.0, 0.0));
        let r = Tyre::new(&rally, 0.33, 4000.0);
        assert!(g(&r, "gravel", 4000.0, 0.0) > 1.15 * g(&t, "gravel", 4000.0, 0.0));
        assert!(g(&t, "asphalt", 4000.0, 0.0) > g(&r, "asphalt", 4000.0, 0.0));
    }
}
