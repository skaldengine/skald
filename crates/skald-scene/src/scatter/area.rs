//! Umrisse, in denen etwas wächst: Äcker, Weinberge, Beete. Verstreut, in Reihen oder nur am Rand.
use super::Rng;
use glam::Vec2;

/// Ein Umriss mit dem Rechteck darum. Es liegt an seiner längsten Kante an, ein schräger Streifen füllt es also fast
struct Area<'a> {
    line: &'a [Vec2],
    /// Richtung der längsten Kante, so laufen die Reihen
    dir: Vec2,
    /// Kleinste Ecke und Größe des Rechtecks: längs und quer
    low: Vec2,
    size: Vec2,
}
/// Alle Umrisse eines Bestands
pub(super) struct Areas<'a> {
    all: Vec<Area<'a>>,
    /// Aufsummiert, wie viel auf jeden entfällt: Fläche oder Umfang
    sum: Vec<f32>,
    row: f32,
    margin: f32,
}

impl<'a> Area<'a> {
    fn new(line: &'a [Vec2]) -> Option<Self> {
        if line.len() < 3 {
            return None;
        }
        let long = edges(line).max_by(|a, b| a.0.distance(a.1).total_cmp(&b.0.distance(b.1)))?;
        let dir = (long.1 - long.0).normalize_or(Vec2::X);
        let flat = |p: &Vec2| Vec2::new(p.dot(dir), p.dot(dir.perp()));
        let low = line.iter().map(flat).fold(Vec2::MAX, Vec2::min);
        let high = line.iter().map(flat).fold(Vec2::MIN, Vec2::max);
        Some(Self { line, dir, low, size: high - low })
    }
    fn round(&self) -> f32 {
        edges(self.line).map(|(a, b)| a.distance(b)).sum()
    }
    /// Irgendwo im Rechteck, bei `row` auf der nächsten Reihe
    fn spot(&self, [s, t]: [f32; 2], row: f32) -> Vec2 {
        let mut q = self.size * Vec2::new(s, t);
        if row > 0.0 {
            // Gleich viel Platz an beiden Rändern
            let count = (self.size.y / row + 0.01).floor().max(1.0);
            let free = (self.size.y - (count - 1.0) * row) * 0.5;
            q.y = free + (t * count).floor().min(count - 1.0) * row;
        }
        let q = self.low + q;
        self.dir * q.x + self.dir.perp() * q.y
    }
    /// Auf dem Umfang bei `s`, bis `t` mal `margin` nach innen
    fn rim(&self, [s, t]: [f32; 2], margin: f32) -> Vec2 {
        let mut left = s * self.round();
        for (a, b) in edges(self.line) {
            let long = a.distance(b);
            if left <= long && long > 0.0 {
                let side = (b - a).perp() / long;
                let p = a + (b - a) * (left / long);
                let q = p + side * t * margin;
                return if inside(self.line, q) { q } else { p - side * t * margin };
            }
            left -= long;
        }
        self.line[0]
    }
}
impl<'a> Areas<'a> {
    pub fn new(all: &'a [Vec<Vec2>], row: f32, margin: f32) -> Self {
        let all: Vec<_> = all.iter().filter_map(|l| Area::new(l)).collect();
        let mut sum = 0.0;
        let part = |a: &Area| {
            sum += if margin > 0.0 { a.round() } else { a.size.x * a.size.y };
            sum
        };
        let sum = all.iter().map(part).collect();
        Self { all, sum, row, margin }
    }
    pub fn holds(&self, p: Vec2) -> bool {
        self.all.iter().any(|a| inside(a.line, p))
    }
    /// Platz in einem der Umrisse, `None`: daneben gewürfelt
    pub fn pick(&self, r: &mut Rng) -> Option<Vec2> {
        let dice = [r.f(), r.f()];
        let x = r.f() * self.sum.last()?;
        let a = &self.all[self.sum.partition_point(|s| *s < x).min(self.all.len() - 1)];
        let p = if self.margin > 0.0 { a.rim(dice, self.margin) } else { a.spot(dice, self.row) };
        inside(a.line, p).then_some(p)
    }
}
/// Alle Kanten, auch die vom letzten zum ersten Punkt
fn edges(line: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    (0..line.len()).map(move |i| (line[i], line[(i + 1) % line.len()]))
}
fn inside(line: &[Vec2], p: Vec2) -> bool {
    let over =
        |(a, b): &(Vec2, Vec2)| (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x;
    edges(line).filter(over).count() % 2 == 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScatterDesc;

    /// Ein schräger Streifen, 40 m lang und 6 m breit
    fn strip() -> Vec<Vec2> {
        let d = Vec2::new(0.8, 0.6);
        let at = |x: f32, y: f32| Vec2::new(100.0, -50.0) + d * x + d.perp() * y;
        vec![at(0.0, 0.0), at(40.0, 0.0), at(40.0, 6.0), at(0.0, 6.0)]
    }
    fn plants(row: f32, margin: f32) -> Vec<Vec2> {
        let d = ScatterDesc {
            models: vec!["a".into()],
            count: 400,
            areas: vec![strip()],
            row,
            margin,
            ..Default::default()
        };
        let all = d.place(None, None, None);
        assert_eq!(all.len(), 400);
        let back = |p: Vec2| {
            let (q, d) = (p - Vec2::new(100.0, -50.0), Vec2::new(0.8, 0.6));
            Vec2::new(q.dot(d), q.dot(d.perp()))
        };
        all.iter().map(|p| back(Vec2::new(p.pos.x, p.pos.z))).collect()
    }
    #[test]
    fn stays_inside() {
        for q in plants(0.0, 0.0) {
            assert!(q.x > -0.01 && q.x < 40.01 && q.y > -0.01 && q.y < 6.01, "{q}");
        }
    }
    #[test]
    fn stands_in_rows() {
        // Sechs Reihen, einen halben Meter vom Rand
        let all = plants(1.0, 0.0);
        assert!(all.iter().all(|q| ((q.y - 0.5) - (q.y - 0.5).round()).abs() < 0.01));
        assert_eq!((0..6).filter(|k| all.iter().any(|q| (q.y - 0.5 - *k as f32).abs() < 0.1)).count(), 6);
    }
    #[test]
    fn stands_at_the_edge() {
        for q in plants(0.0, 0.5) {
            let edge = q.x.min(40.0 - q.x).min(q.y).min(6.0 - q.y);
            assert!((-0.01..0.51).contains(&edge), "{q}");
        }
    }
}
