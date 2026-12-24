//! Wie schnell ein Auto ist, als eine Zahl: eine gerechnete Runde auf einem gedachten Kurs mit Geraden, Kehren und langen
//! Kurven. Danach teilen Meisterschaften ihre Klassen ein, und eine Werkstatt zeigt, was ein Teil bringt.
use crate::{
    CarDesc, G, along,
    desc::TyreDesc,
    track::{Line, Skill, pace},
};
use serde::Serialize;

/// Meter und Halbmesser, 0 = gerade. Von der Kehre bis zur schnellen Biegung kommt alles vor
const COURSE: [(f32, f32); 16] = [
    (620.0, 0.0),
    (75.0, 24.0),
    (180.0, 0.0),
    (95.0, 60.0),
    (60.0, 0.0),
    (110.0, 70.0),
    (260.0, 0.0),
    (170.0, 130.0),
    (120.0, 0.0),
    (60.0, 32.0),
    (60.0, 34.0),
    (330.0, 0.0),
    (230.0, 210.0),
    (90.0, 0.0),
    (70.0, 45.0),
    (170.0, 0.0),
];
const STEP: f32 = 5.0;
/// Punkte je m/s im Mittel und das Mittel, bei dem sie anfangen: Ein Kompaktauto hat etwa 500, ein Sportwagen 680
const POINTS: (f32, f32) = (30.0, 15.0);
const HUNDRED: f32 = 100.0 / 3.6;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rating {
    /// 100 bis 999
    pub points: u32,
    /// Sekunden für den gedachten Kurs
    pub lap: f32,
    /// m/s
    pub top: f32,
    /// Sekunden bis 100 km/h und Meter zurück bis zum Stand. Ohne genug Kraft: nil
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprint: Option<f32>,
    pub stop: f32,
    /// Querbeschleunigung in g
    pub side: f32,
    pub kw: f32,
    pub nm: f32,
    pub kg: f32,
}
fn course() -> Line {
    let k: Vec<f32> = COURSE
        .iter()
        .flat_map(|(len, r)| std::iter::repeat_n(if *r > 0.0 { 1.0 / r } else { 0.0 }, (len / STEP).round() as usize))
        .collect();
    let zero = vec![0.0; k.len()];
    Line {
        step: STEP,
        t: zero.clone(),
        p: vec![],
        up: zero.clone(),
        bank: zero.clone(),
        slope: zero,
        dist: vec![STEP; k.len()],
        k,
        closed: true,
    }
}
/// Was an der Vorderkante zieht, abzüglich der Luft, m/s²
fn push(s: &Skill, v: f32) -> f32 {
    let press = G + v * v * s.down / s.mass;
    (along(&s.pull, v) / s.mass).min(s.brake * s.drive * press) - s.drag * v * v / s.mass
}
impl Rating {
    pub fn of(d: &CarDesc, t: &[TyreDesc; 2]) -> Self {
        let s = Skill::of(d, t, 0.0);
        let line = course();
        let lap = pace(&line, &s, 1.0, &|_| 1.0).lap.max(1.0);
        let mean = STEP * line.k.len() as f32 / lap;
        let points = ((mean - POINTS.1) * POINTS.0).clamp(100.0, 999.0) as u32;
        let (mut time, mut v, h) = (0.0, 0.0f32, 0.02);
        while v < HUNDRED && time < 60.0 {
            v += push(&s, v) * h;
            time += h;
        }
        let top = (1..=240).map(|k| k as f32 * 0.5).take_while(|v| push(&s, *v) > 0.0).last().unwrap_or(0.0);
        let side = |v: f32| s.side * (1.0 + v * v * s.down / s.mass / G);
        let hold = s.brake * (G + 0.4 * HUNDRED * HUNDRED * s.down / s.mass);
        Self {
            points,
            lap,
            top,
            sprint: (v >= HUNDRED).then_some(time),
            stop: HUNDRED * HUNDRED * 0.5 / hold.max(0.1),
            side: side(HUNDRED),
            kw: d.engine.power().0 / 1000.0,
            nm: d.engine.peak(),
            kg: d.mass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desc::Tune;

    fn of(name: &str) -> Rating {
        let (d, t) = CarDesc::preset(name).unwrap();
        Rating::of(&d, &t)
    }
    #[test]
    fn faster_cars_have_more_points() {
        let [small, muscle, gt] = ["hatchback", "muscle", "gt"].map(of);
        assert!(small.points + 40 < muscle.points && muscle.points + 60 < gt.points, "{small:?} {muscle:?} {gt:?}");
        assert!((450..550).contains(&small.points) && (620..740).contains(&gt.points), "{small:?} {gt:?}");
        assert!(gt.sprint.unwrap() < small.sprint.unwrap() && gt.stop < small.stop && gt.top > small.top);
        assert!((2.4..5.0).contains(&gt.sprint.unwrap()) && (25.0..40.0).contains(&gt.stop), "{gt:?}");
    }
    #[test]
    fn every_part_counts() {
        let (d, t) = CarDesc::preset("gt").unwrap();
        let was = Rating::of(&d, &t).points;
        for text in [
            "scale = { 'engine.torque' = 1.15 }",
            "scale = { mass = 0.85 }",
            "set = { 'axles.tyre' = 'slick' }",
            "add = { 'aero.front' = 1.0, 'aero.rear' = 1.4 }",
        ] {
            let (d, t) = d.tuned(&[toml::from_str::<Tune>(text).unwrap()], &|_| None).unwrap();
            assert!(Rating::of(&d, &t).points > was, "{text}");
        }
    }
}
