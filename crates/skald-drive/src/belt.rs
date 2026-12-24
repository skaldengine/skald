//! Ketten: wo eine halbe Kette den Boden berührt, und die Schleife, die ihre Glieder um die Rollen ziehen.
use crate::{
    probe::{Contact, Rim},
    surface::Ground,
};
use glam::{Vec2, Vec3};

/// Unterseite einer halben Kette: `half` nach beiden Seiten flach, danach steigt sie zum Rad am Ende hin an
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub half: f32,
    /// So weit und so hoch reicht der Anstieg, m
    pub nose: [f32; 2],
    /// Der Anstieg liegt vorn
    pub ahead: bool,
}
/// Tiefer drückt eine Kante nicht auf einmal, m: Die Kette klettert, sie springt nicht
const DEEP: f32 = 0.14;

/// Eine Kette überbrückt, was kürzer ist als sie. Tasten drei Stellen der flachen Seite und zwei am Anstieg den Boden ab,
/// drückt sie dort, wo sie aufliegt, und zwar im Mittel: Auf einer Kante trägt nur ein Teil von ihr
pub fn contact(g: &dyn Ground, r: &Rim, s: &Shape) -> Option<Contact> {
    // Höher als die Achse eines Rads: Eine Stufe liegt oft schon im Weg, bevor die Kette darauf steht
    let lift = r.radius * 1.2;
    let reach = lift + r.radius * 1.5;
    let out = if s.ahead { r.fwd } else { -r.fwd };
    // Tiefe, Ort, Lot des Bodens und Belag. `low`: So hoch liegt die Unterseite hier
    let probe = |x: f32, low: f32| {
        let off = out * x;
        let spot = g.cast(r.hub + off + r.up * lift, -r.up, reach)?;
        let depth = r.radius - low - (spot.dist - lift);
        Some(Contact { depth, at: r.hub + off + r.up * (lift - spot.dist), normal: spot.normal, spot })
    };
    let mid = probe(0.0, 0.0);
    if let Some(c) = mid.filter(|c| c.spot.even) {
        return (c.depth > 0.0).then_some(c);
    }
    let [run, rise] = s.nose;
    // Am Anstieg stößt die Kette schräg an und schiebt sich hinauf
    let slope = (r.up * run - out * rise).normalize_or(r.up);
    let steep = |c: Contact| {
        let own = c.normal.dot(r.up) > slope.dot(r.up);
        Contact { normal: if own { slope } else { c.normal }, ..c }
    };
    let flat = [probe(-s.half, 0.0), mid, probe(s.half, 0.0)].map(|c| c.map(|c| (c, 1.0 / 3.0)));
    let nose = [0.5, 1.0].map(|k| probe(s.half + run * k, rise * k).map(|c| (steep(c), 0.5)));
    let mut sum = (0.0, Vec3::ZERO, Vec3::ZERO);
    let mut best: Option<Contact> = None;
    for (c, share) in flat.into_iter().chain(nose).flatten().filter(|(c, _)| c.depth > 0.0) {
        let w = c.depth * share;
        sum = (sum.0 + w, sum.1 + c.at * w, sum.2 + c.normal * w);
        if best.is_none_or(|b| c.depth > b.depth) {
            best = Some(c);
        }
    }
    let (depth, at, normal) = (sum.0.min(DEEP), sum.1 / sum.0, sum.2.normalize_or(r.up));
    best.map(|b| Contact { depth, at, normal, spot: b.spot })
}

/// Eine geschlossene Schleife, von der Seite gesehen: x nach hinten, y nach oben
#[derive(Clone, Debug, Default)]
pub struct Loop {
    /// Ecken und wie weit es bis dorthin ist
    points: Vec<(Vec2, f32)>,
    pub len: f32,
}
/// Eine Hälfte der Hülle über Punkte, die der Reihe nach kommen
fn stretch(hull: &mut Vec<Vec2>, points: impl Iterator<Item = Vec2>) {
    let from = hull.len();
    for p in points {
        while hull.len() >= from + 2 {
            let (a, b) = (hull[hull.len() - 2], hull[hull.len() - 1]);
            if (b - a).perp_dot(p - b) > 1e-7 {
                break;
            }
            hull.pop();
        }
        hull.push(p);
    }
    // Der letzte Punkt ist der erste der anderen Hälfte
    hull.pop();
}
/// So fein sind die Bögen um ein Rad geteilt
const FINE: usize = 24;

impl Loop {
    /// Straff um alle Räder herum: Achse und Halbmesser. Unten läuft sie von vorn nach hinten
    pub fn around(wheels: &[(Vec2, f32)]) -> Self {
        let on = |k: usize| Vec2::from_angle(k as f32 / FINE as f32 * std::f32::consts::TAU);
        let mut all: Vec<Vec2> = wheels.iter().flat_map(|(m, r)| (0..FINE).map(move |k| *m + on(k) * *r)).collect();
        all.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        // Erst die untere Hälfte der Hülle, dann die obere
        let mut hull: Vec<Vec2> = vec![];
        stretch(&mut hull, all.iter().copied());
        stretch(&mut hull, all.iter().rev().copied());
        let mut len = 0.0;
        let n = hull.len();
        let mut points = vec![];
        for k in 0..n {
            points.push((hull[k], len));
            len += hull[k].distance(hull[(k + 1) % n]);
        }
        Self { points, len }
    }
    /// Ort nach `s` Metern und die Richtung, in die es weitergeht
    pub fn at(&self, s: f32) -> (Vec2, Vec2) {
        if self.len <= 0.0 {
            return (Vec2::ZERO, Vec2::X);
        }
        let s = s.rem_euclid(self.len);
        let k = self.points.partition_point(|p| p.1 <= s).max(1) - 1;
        let (a, from) = self.points[k];
        let b = self.points[(k + 1) % self.points.len()].0;
        let way = (b - a).normalize_or(Vec2::X);
        (a + way * (s - from), way)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface::Spot;

    #[test]
    fn the_loop_is_tight_and_closed() {
        let l = Loop::around(&[(Vec2::new(-2.0, 0.5), 0.5), (Vec2::new(0.0, 0.5), 0.5), (Vec2::new(2.0, 0.5), 0.5)]);
        let want = 8.0 + std::f32::consts::PI;
        assert!((l.len - want).abs() < 0.03, "{} instead of {want}", l.len);
        for k in 0..100 {
            let (p, way) = l.at(l.len * k as f32 / 100.0);
            let off = p.distance(Vec2::new(p.x.clamp(-2.0, 2.0), 0.5));
            assert!((off - 0.5).abs() < 0.01, "{p}");
            // Unten nach hinten, oben nach vorn
            assert!(p.x.abs() > 1.9 || way.x * (0.5 - p.y) > 0.4, "{p} {way}");
        }
        assert!(l.at(l.len + 0.3).0.distance(l.at(0.3).0) < 1e-3 && l.at(-0.2).0.is_finite());
    }
    /// Eine Stufe quer zur Fahrt bei `at`, `high` hoch
    struct Step(f32, f32);
    impl Ground for Step {
        fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
            let y = if from.z < self.0 { self.1 } else { 0.0 };
            let dist = (from.y - y) / -dir.y;
            (0.0..=max).contains(&dist).then_some(Spot {
                dist,
                normal: Vec3::Y,
                surface: 0,
                grip: 1.0,
                wet: 0.0,
                even: false,
                who: 0,
                vel: Vec3::ZERO,
            })
        }
    }
    #[test]
    fn a_step_lifts_the_front_and_pushes_back() {
        let s = Shape { half: 1.0, nose: [0.7, 0.5], ahead: true };
        let up = Vec3::Y;
        let r = Rim { hub: up * 0.33, up, fwd: Vec3::NEG_Z, axis: Vec3::X, radius: 0.35, width: 0.4 };
        let flat = contact(&Step(-9.0, 0.3), &r, &s).unwrap();
        assert!((flat.depth - 0.02).abs() < 1e-4 && flat.at.z.abs() < 1e-3 && flat.normal.y > 0.999);
        // Unter dem Anstieg ist noch Platz
        let near = contact(&Step(-1.6, 0.3), &r, &s).unwrap();
        assert!((near.depth - 0.02).abs() < 1e-4, "{}", near.depth);
        let on = contact(&Step(-1.3, 0.3), &r, &s).unwrap();
        assert!(on.depth > 0.03 && on.at.z < -0.4 && on.normal.z > 0.1, "{on:?}");
        // Über einem Abgrund trägt nichts
        assert!(contact(&Step(9.0, -5.0), &r, &s).is_none());
    }
}
