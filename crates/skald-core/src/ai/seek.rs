//! Den besten Platz finden: Orte ringsum bewerten nach Deckung, Sicht, Abstand, Flanke, Licht, Weg. Jede Note bleibt
//! einzeln stehen, damit man sieht, warum einer gewinnt.
use super::{Ai, sense::sight_clear};
use crate::world::World;
use glam::{Vec2, Vec3};
use skald_nav::{Field, Spot};

#[derive(Clone, Debug)]
pub struct Seek {
    pub center: Vec3,
    pub radius: f32,
    /// Abstand der Orte
    pub step: f32,
    pub net: usize,
    /// Von hier muss man hinkommen
    pub from: Option<Vec3>,
    /// Statt eines Rasters diese Orte
    pub points: Vec<Vec3>,
    pub tests: Vec<(String, f32, Test)>,
    pub most: usize,
}
/// Jede Prüfung ergibt eine Note von 0 bis 1
#[derive(Clone, Debug)]
pub enum Test {
    /// Entfernung zu einem Ort zwischen zwei Grenzen
    Range(Vec3, f32, f32),
    /// Kurzer Weg
    Path,
    /// Freie Sicht auf einen Ort, im Stehen
    Sight(Vec3),
    /// Schutz vor einem Ort, am besten einer, über den man noch hinwegschauen kann
    Cover(Vec3),
    /// Seitlich oder hinter jemandem, der in diese Richtung schaut
    Flank(Vec3, Vec3),
    /// Abstand zu anderen
    Apart(Vec<Vec3>, f32),
    Dark,
    Bright,
    /// Höher als dieser Ort
    Above(Vec3),
    /// Weg von einem Ort, im Vergleich zu jetzt
    Away(Vec3),
}
#[derive(Clone, Debug)]
pub struct Found {
    pub at: Vec3,
    pub score: f32,
    pub notes: Vec<f32>,
}
/// Nur für die aussichtsreichsten lohnen sich Sehstrahlen
const FINALS: usize = 32;
const EYE: Vec3 = Vec3::new(0.0, 1.62, 0.0);
const LOW: Vec3 = Vec3::new(0.0, 0.75, 0.0);

impl Test {
    fn dear(&self) -> bool {
        matches!(self, Self::Sight(_) | Self::Cover(_) | Self::Dark | Self::Bright)
    }
}
/// 1 zwischen den Grenzen, draußen fällt es über ein paar Meter ab
fn within(d: f32, low: f32, high: f32) -> f32 {
    let off = (low - d).max(d - high).max(0.0);
    (1.0 - off / (0.35 * (high - low).max(4.0))).max(0.0)
}
impl Ai {
    pub fn seek(&mut self, w: &World, s: &Seek) -> Vec<Found> {
        let Some(nav) = &mut self.nav else { return vec![] };
        let start = s.from.and_then(|p| nav.spot(s.net, p));
        let mesh = &nav.nets[s.net].mesh;
        let mut spots: Vec<Spot> = vec![];
        if s.points.is_empty() {
            let n = (s.radius / s.step.max(0.3)).floor().min(24.0) as i32;
            for (i, j) in (-n..=n).flat_map(|i| (-n..=n).map(move |j| (i, j))) {
                // Jede zweite Reihe versetzt, sonst liegen alle auf Geraden
                let off = Vec2::new(i as f32 + 0.5 * (j & 1) as f32, j as f32) * s.step;
                if off.length() <= s.radius {
                    spots.extend(mesh.nearest(s.center + Vec3::new(off.x, 0.0, off.y), s.step * 0.45, 3.0));
                }
            }
        } else {
            spots.extend(s.points.iter().filter_map(|p| mesh.nearest(*p, 1.0, 1.5)));
        }
        spots.retain(|p| start.is_none_or(|a| mesh.joined(a, *p)));
        let field = start.filter(|_| s.tests.iter().any(|t| matches!(t.2, Test::Path))).map(|a| {
            let mut scratch = std::mem::take(&mut nav.scratch);
            let f = nav.filter(&Default::default());
            let r = nav.nets[s.net].mesh.field(&mut scratch, a, &f, s.radius * 4.0 + 30.0);
            nav.scratch = scratch;
            r
        });
        let mut all: Vec<(Spot, Found)> = spots
            .into_iter()
            .map(|p| (p, Found { at: p.at, score: 0.0, notes: vec![f32::NAN; s.tests.len()] }))
            .collect();
        for (p, f) in &mut all {
            self.grade(w, s, (p, field.as_ref()), f, false);
        }
        let best = |a: &(Spot, Found), b: &(Spot, Found)| b.1.score.total_cmp(&a.1.score);
        all.sort_by(best);
        all.truncate(FINALS);
        for (p, f) in &mut all {
            self.grade(w, s, (p, field.as_ref()), f, true);
        }
        all.sort_by(best);
        let mut out: Vec<Found> = all.into_iter().map(|a| a.1).filter(|f| f.score > 0.0).collect();
        out.truncate(s.most);
        self.show.seeks(&out, w.time);
        out
    }
    /// Noten geben und zusammenrechnen: gewichtetes Mittel, eine glatte Null verdirbt alles
    fn grade(&mut self, w: &World, s: &Seek, (p, field): (&Spot, Option<&Field>), f: &mut Found, dear: bool) {
        let (mut sum, mut all, mut veto) = (0.0, 0.0, 1.0);
        for (k, (_, weight, t)) in s.tests.iter().enumerate() {
            if t.dear() && !dear {
                continue;
            }
            if f.notes[k].is_nan() {
                f.notes[k] = self.note(w, t, p, field);
            }
            let n = f.notes[k];
            (sum, all) = (sum + n * weight, all + weight);
            veto *= if n <= 0.0 && *weight >= 1.0 { 0.1 } else { 1.0 };
        }
        f.score = if all > 0.0 { sum / all * veto } else { 1.0 };
    }
    fn note(&mut self, w: &World, t: &Test, p: &Spot, field: Option<&Field>) -> f32 {
        let at = p.at;
        let flat = |v: Vec3| v.with_y(0.0);
        match t {
            Test::Range(o, low, high) => within(at.distance(*o), *low, *high),
            Test::Path => field.and_then(|f| f.distance(*p)).map_or(0.0, |d| 1.0 / (1.0 + d / 12.0)),
            Test::Sight(o) => f32::from(sight_clear(w, at + EYE, *o + EYE * 0.8)),
            Test::Cover(o) => match (sight_clear(w, *o + EYE, at + LOW), sight_clear(w, at + EYE, *o + EYE)) {
                (true, _) => 0.0,
                (false, true) => 1.0,
                (false, false) => 0.65,
            },
            Test::Flank(o, dir) => {
                let (a, b) = (flat(at - *o).normalize_or_zero(), flat(*dir).normalize_or_zero());
                // Genau davor 0, seitlich 0,7, dahinter 1
                (1.0 - (a.dot(b) + 1.0) * 0.5).powf(0.55)
            }
            Test::Apart(o, gap) => o.iter().map(|q| (at.distance(*q) / gap.max(0.1)).min(1.0)).fold(1.0, f32::min),
            Test::Dark => 1.0 - self.senses.light(w, at + Vec3::Y, None),
            Test::Bright => self.senses.light(w, at + Vec3::Y, None),
            Test::Above(o) => ((at.y - o.y) / 3.0).clamp(0.0, 1.0),
            Test::Away(o) => (at.distance(*o) / 25.0).min(1.0),
        }
    }
}
