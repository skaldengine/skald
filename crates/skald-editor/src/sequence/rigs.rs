//! Kamerafahrten vom Set, gerechnet wie in `skald/cutscene/rigs`.
use super::{
    eval::{num, vec},
    set::ahead,
};
use crate::pose;
use glam::Vec3;
use skald_edit::Value;

/// Eine Zahl oder Anfang und Ende
fn two(r: &Value, key: &str, or: f32) -> (f32, f32) {
    match r.get(key) {
        Some(Value::Array(a)) => {
            let n = |i: usize| a.get(i).and_then(|v| v.as_f64()).unwrap_or(or as f64) as f32;
            (n(0), n(1))
        }
        _ => num(r, key).map_or((or, or), |v| (v, v)),
    }
}
/// `at`: das Ziel, `yaw`: wohin es blickt, `k`: 0 bis 1. Rückgabe: Ort, Blickziel und eigener Bildwinkel
pub fn at(r: &Value, at: Vec3, yaw: f32, k: f32) -> Option<(Vec3, Vec3, Option<f32>)> {
    let mix = |v: (f32, f32)| v.0 + (v.1 - v.0) * k;
    let round = |d: f32, h: f32, y: f32| at + ahead(y) * d + Vec3::Y * h;
    let kind = r.get("kind").and_then(|v| v.as_str())?;
    let turn = two(r, "yaw", 0.0);
    Some(match kind {
        "dolly" | "orbit" => (round(mix(two(r, "dist", 4.0)), mix(two(r, "height", 0.0)), mix(turn)), at, None),
        "crane" => {
            let arc = 1.0 - 0.14 * (k * std::f32::consts::PI).sin();
            (round(mix(two(r, "dist", 5.0)) * arc, mix(two(r, "height", 3.0)), mix(turn)), at, None)
        }
        "follow" => {
            let o = vec(r, "offset").unwrap_or(Vec3::new(1.2, 0.3, 2.2));
            let f = ahead(yaw);
            (at + f.cross(Vec3::Y) * o.x + Vec3::Y * o.y - f * o.z, at, None)
        }
        "vertigo" => {
            let d = mix(two(r, "dist", 4.0));
            let fov = 2.0 * (num(r, "size").unwrap_or(1.2) / 2.0 / d.max(0.01)).atan().to_degrees();
            (round(d, two(r, "height", 0.0).0, turn.0), at, Some(fov))
        }
        "rail" => {
            let p: Vec<Vec3> = r.get("points")?.as_array()?.iter().filter_map(pose::vec3).collect();
            (Rail::new(&p)?.at(k), at, None)
        }
        _ => return None,
    })
}
/// Glatte Kurve durch Punkte in gleichmäßigem Tempo (Catmull-Rom, nach Länge abgetastet)
pub struct Rail {
    /// Weg bis hierher und Stelle, sechzehn je Abschnitt
    steps: Vec<(f32, Vec3)>,
}
impl Rail {
    pub fn new(p: &[Vec3]) -> Option<Self> {
        let n = p.len();
        if n < 2 {
            return Some(Self { steps: vec![(0.0, *p.first()?)] });
        }
        let at = |i: usize, t: f32| {
            let (a, b, c, d) = (p[i.saturating_sub(1)], p[i], p[(i + 1).min(n - 1)], p[(i + 2).min(n - 1)]);
            (b * 2.0
                + (c - a) * t
                + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t)
                + (b * 3.0 - a - c * 3.0 + d) * (t * t * t))
                * 0.5
        };
        let (mut long, mut last, mut steps) = (0.0, p[0], vec![(0.0, p[0])]);
        for (i, s) in (0..n - 1).flat_map(|i| (1..=16).map(move |s| (i, s))) {
            let q = at(i, s as f32 / 16.0);
            long += q.distance(last);
            last = q;
            steps.push((long, q));
        }
        Some(Self { steps })
    }
    pub fn long(&self) -> f32 {
        self.steps.last().map_or(0.0, |s| s.0)
    }
    /// Weg bis zum Punkt `i`
    pub fn mark(&self, i: usize) -> f32 {
        self.steps[(i * 16).min(self.steps.len() - 1)].0
    }
    /// `k`: Anteil des ganzen Wegs
    pub fn at(&self, k: f32) -> Vec3 {
        let steps = &self.steps;
        if steps.len() < 2 {
            return steps[0].1;
        }
        let want = k.clamp(0.0, 1.0) * self.long();
        let i = steps.partition_point(|s| s.0 <= want).clamp(1, steps.len() - 1);
        let (a, b) = (steps[i - 1], steps[i]);
        a.1.lerp(b.1, if b.0 > a.0 { (want - a.0) / (b.0 - a.0) } else { 0.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::json;
    #[test]
    fn a_dolly_moves_towards_its_target() {
        let r = json!({ "kind": "dolly", "dist": [4, 2], "height": 1, "yaw": 90 });
        let (p, l, _) = at(&r, Vec3::ZERO, 0.0, 0.0).unwrap();
        assert!(p.distance(Vec3::new(-4.0, 1.0, 0.0)) < 1e-3 && l == Vec3::ZERO, "{p}");
        assert!((at(&r, Vec3::ZERO, 0.0, 1.0).unwrap().0.x + 2.0).abs() < 1e-3);
        assert!(at(&json!({ "kind": "nosuch" }), Vec3::ZERO, 0.0, 0.0).is_none());
    }
    #[test]
    fn a_rail_has_an_even_pace() {
        let p = [Vec3::ZERO, Vec3::X * 3.0, Vec3::X * 10.0];
        let q = [0.0, 0.25, 0.5, 0.75, 1.0].map(|k| Rail::new(&p).unwrap().at(k).x);
        let d: Vec<f32> = q.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(d.iter().all(|x| (x - 2.5).abs() < 0.3), "{d:?}");
        let r = Rail::new(&p).unwrap();
        assert!((r.mark(1) - 3.0).abs() < 0.1 && (r.mark(2) - r.long()).abs() < 1e-4, "{}", r.mark(1));
    }
}
