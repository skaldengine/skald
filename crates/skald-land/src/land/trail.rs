//! Straßen mit `find = true`: Zwischen den Punkten der Datei suchen sie sich ihren Weg. Das dauert je Straße bis zu einer
//! Sekunde, deshalb wird er aufgehoben.
use super::{Land, Sources, Use, cache};
use crate::{
    desc::{Knot, SplineDesc},
    way::Seek,
};
use anyhow::{Context, Result};
use glam::Vec2;
use twox_hash::XxHash3_64;

/// Ändert sich, wenn sich die Suche ändert
const VERSION: u32 = 2;

/// Je Strecke zwischen zwei Punkten der Datei die Punkte dazwischen
pub(super) type Runs = Vec<Vec<Vec2>>;

impl Land {
    /// Alle Punkte, durch die sie führt. Die Straßen vor ihr liegen schon da
    pub(super) fn trail(&mut self, d: &SplineDesc, from: &Sources) -> Result<Vec<Knot>> {
        let knots = d.knots()?;
        if !d.find {
            return Ok(knots);
        }
        if let Some(runs) = self.runs.get(&d.name) {
            // Nach dieser hat sich schon der Boden gerichtet
            return Ok(join(d, &knots, runs));
        }
        let name = self.trail_file(d, from)?;
        let old = from.keep.and_then(|k| k.get(&name)).and_then(|b| cache::points(&b));
        let runs = old.filter(|r| r.len() == legs(d, &knots)).unwrap_or_else(|| {
            let runs = self.walk(d, &knots);
            if let Some(k) = from.keep {
                k.put(&name, &cache::pack_points(&runs));
            }
            runs
        });
        self.kept.push(name);
        let all = join(d, &knots, &runs);
        self.runs.insert(d.name.clone(), runs);
        Ok(all)
    }
    fn walk(&self, d: &SplineDesc, knots: &[Knot]) -> Runs {
        let height = |p: Vec2, least: f32| self.height(p, least, Use::Walk);
        let wet = |p: Vec2| self.water(p).is_some_and(|w| self.height(p, 0.5, Use::Walk) < w + 0.1);
        let grade = if d.grade().is_finite() { d.grade() } else { 0.3 };
        let half = self.desc.size * 0.5;
        let s = Seek { height: &height, wet: &wet, half, grade, width: d.width() };
        let mut dir = None;
        let at = |i: usize| Vec2::new(knots[i % knots.len()].x, knots[i % knots.len()].z);
        (0..legs(d, knots)).map(|i| s.leg(at(i), at(i + 1), &mut dir)).collect()
    }
    /// Hängt von allem ab, was vor ihr den Boden formt
    fn trail_file(&self, d: &SplineDesc, from: &Sources) -> Result<String> {
        let mut own = crate::LandDesc { layer: self.desc.layer.clone(), ..Default::default() };
        own.layer.iter_mut().for_each(|l| l.water = None);
        own.spline = self.desc.spline.iter().take_while(|s| s.name != d.name).chain([d]).cloned().collect();
        let mut text = toml::to_string(&own).context("the splines cannot be written down")?;
        text.push_str(&format!("#{VERSION} {:x} {}", self.hash, self.ahead));
        text.push_str(&cache::images(&self.desc.layer, from)?);
        Ok(format!("{:016x}.way", XxHash3_64::oneshot(text.as_bytes())))
    }
}
pub(super) fn legs(d: &SplineDesc, knots: &[Knot]) -> usize {
    if d.closed { knots.len() } else { knots.len() - 1 }
}
/// Die gefundenen Punkte zwischen die der Datei. Deren Breite geht von einem zum nächsten über
pub(super) fn join(d: &SplineDesc, knots: &[Knot], runs: &[Vec<Vec2>]) -> Vec<Knot> {
    let mut out = vec![];
    for (i, a) in knots.iter().enumerate() {
        out.push(*a);
        let b = &knots[(i + 1) % knots.len()];
        let Some(run) = runs.get(i) else { continue };
        let wide = |k: &Knot| k.width.unwrap_or(d.width());
        out.extend(run.iter().enumerate().map(|(k, p)| {
            let t = (k + 1) as f32 / (run.len() + 1) as f32;
            Knot { x: p.x, z: p.y, width: Some(wide(a) + (wide(b) - wide(a)) * t), bank: None, y: None }
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        LandDesc,
        land::{Keep, tests::Shelf},
    };
    use glam::Vec3Swizzles;

    const HILL: &str = r#"
size = 1024
grid = 2
horizon = 0
[[layer]]
kind = "tilt"
height = 300
angle = 270
[[spline]]
name = "pass"
kind = "road"
find = true
rows = """
200 0
-150 40
"""
"#;
    #[test]
    fn a_road_finds_its_way_up_and_keeps_it() {
        let shelf = Shelf::default();
        let make = |text: &str| {
            let d = LandDesc::parse(&[("hill.toml".into(), text.into())]).unwrap();
            Land::new(d, &Sources { read: &|n| anyhow::bail!("no file {n}"), keep: Some(&shelf) }).unwrap()
        };
        let (a, b) = (make(HILL), make(HILL));
        let way = &a.line("pass").unwrap().way;
        // 30 Prozent über 350 m sind hundert Meter Höhe, und die brauchen bei zehn Prozent einen Kilometer
        assert!(way.length() > 850.0, "{}", way.length());
        assert_eq!(way.length(), b.line("pass").unwrap().way.length());
        assert!(a.kept.len() == 1 && shelf.get(&a.kept[0]).is_some());
        let deep = |p: Vec2| {
            let s = way.nearest(p).s;
            (way.at(s).pos.y - (p.x / 1024.0 * 300.0)).abs()
        };
        let worst = way.points().step_by(20).map(|s| deep(s.pos.xz())).fold(0.0, f32::max);
        assert!(worst < 14.0, "{worst}");
        // Andere Punkte, anderer Weg
        assert_ne!(make(&HILL.replace("-150 40", "-150 60")).kept, a.kept);
    }
    #[test]
    fn another_picture_means_another_way() {
        let text = "size = 256\nhorizon = 0\n[[layer]]\nkind = \"image\"\nfile = \"a.r16\"\nheight = [0, 40]\n\
                    [[spline]]\nname = \"pass\"\nkind = \"road\"\nfind = true\nrows = \"-60 0\\n60 10\"\n";
        let make = |v: u16| {
            let d = LandDesc::parse(&[("a.toml".into(), text.into())]).unwrap();
            let read = |_: &str| anyhow::Ok([0, v, 0, v].into_iter().flat_map(u16::to_le_bytes).collect::<Vec<u8>>());
            Land::new(d, &Sources { read: &read, keep: None }).unwrap().kept
        };
        assert_ne!(make(9000), make(60000));
    }
}
