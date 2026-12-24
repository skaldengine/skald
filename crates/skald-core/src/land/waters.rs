//! Flüsse, Seen und Meer eines Landes als `[[water]]`. Das ganze Land voll Wasser fasst keine Karte: In der Welt steht
//! immer nur, was um die Kamera liegt, weiter weg malt der Boden es auf.
use crate::basin::{Surface, apart};
use anyhow::{Context, Result};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_land::{Land, Line};
use skald_render::{Shore, WaterDesc};
use std::sync::Arc;

/// So weit ab der Mitte reicht echtes Wasser
pub const REACH: f32 = 500.0;
/// Ein Punkt des Laufs je so vielen Metern, in Stromschnellen mehr
const CALM: f32 = 6.0;
/// Ab diesem Gefälle zählt jeder Meter
const RAPID: f32 = 0.2;
/// Steiler fällt Wasser, dort trägt es nichts
const FALL: f32 = 0.75;

pub struct Waters {
    lakes: Vec<WaterDesc>,
    /// Jeder mit dem Fortschritt seines Musters je Punkt
    rivers: Vec<(WaterDesc, Vec<f32>)>,
    sea: Option<WaterDesc>,
}
fn read(t: Option<&toml::Table>, name: &str) -> Result<WaterDesc> {
    let mut d: WaterDesc = match t {
        Some(t) => toml::Value::Table(t.clone()).try_into().with_context(|| format!("'{name}', water"))?,
        None => WaterDesc::default(),
    };
    (d.name, d.land) = (name.into(), true);
    Ok(d)
}
/// Punkte des Laufs: weit auseinander, wo er ruhig fließt. Dicht auch einen Meter vor und hinter jeder Stufe, sonst
/// rundet die Kurve dazwischen ihre Kante ab
fn course(l: &Line) -> Vec<[f32; 4]> {
    let mut out: Vec<[f32; 4]> = vec![];
    let mut last = f32::MIN;
    let end = l.way.length();
    let count = (end / l.way.step()).round() as usize;
    let steep = |s: f32| l.way.at(s.clamp(0.0, end)).grade.abs() > RAPID;
    for i in 0..=count {
        let s = i as f32 * l.way.step();
        let p = l.way.at(s);
        let gap = if [s - 1.0, s, s + 1.0].into_iter().any(steep) { 1.0 } else { CALM };
        if s - last >= gap - 0.01 || i == count {
            out.push([p.pos.x, p.pos.y, p.pos.z, p.width]);
            last = s;
        }
    }
    out
}
impl Waters {
    pub fn new(land: &Land) -> Result<Self> {
        let keys = |layer: usize| land.desc.layer.get(layer).and_then(|l| l.water.as_ref());
        let mut lakes = vec![];
        for l in &land.lakes {
            let mut d = read(keys(l.layer), &l.name)?;
            let (lo, hi) = (l.lo - 12.0, l.hi + 12.0);
            let (mid, size) = ((lo + hi) * 0.5, hi - lo);
            (d.pos, d.size) = (Vec3::new(mid.x, l.level, mid.y), size.into());
            d.shore = land.shore.as_ref().map(|f| {
                let step = f.step;
                let (cols, rows) = ((size.x / step) as usize + 2, (size.y / step) as usize + 2);
                let at = |k: usize| f.linear(lo + Vec2::new((k % cols) as f32, (k / cols) as f32) * step);
                Arc::new(Shore { lo, step, cols, v: (0..cols * rows).map(at).collect() })
            });
            lakes.push(d);
        }
        let mut rivers = vec![];
        for l in &land.lines {
            let Some(r) = l.river else { continue };
            let mut d = read(keys(r.layer), &l.name)?;
            d.path = course(l);
            let clock = d.clock();
            rivers.push((d, clock));
        }
        let sea = land.desc.sea.map(|y| -> Result<_> {
            let mut d = read(land.desc.sea_water.as_ref(), "sea")?;
            (d.pos, d.size) = (Vec3::Y * y, [land.desc.horizon * 2.0; 2]);
            Ok(d)
        });
        Ok(Self { lakes, rivers, sea: sea.transpose()? })
    }
    pub fn every(&self) -> impl Iterator<Item = &WaterDesc> {
        self.lakes.iter().chain(self.rivers.iter().map(|r| &r.0)).chain(&self.sea)
    }
    pub fn any(&self) -> bool {
        !self.lakes.is_empty() || !self.rivers.is_empty() || self.sea.is_some()
    }
    /// Fluss oder See an dieser Stelle, wie das Land sie kennt: auch weit weg von jeder Kamera. Von mehreren der, der
    /// zur Höhe von `p` gehört, dazu seine Stelle in [`Self::every`]. Das Meer fehlt, es reicht in der Welt überallhin
    pub fn at(&self, land: &Land, p: Vec3) -> Option<(Surface, usize)> {
        let at = p.xz();
        let still = |y: f32, flow: Vec3| Surface { y, depth: f32::MAX, flow, normal: Vec3::Y };
        let lake = land.lake_at(at).and_then(|l| {
            let k = land.lakes.iter().position(|k| std::ptr::eq(k, l))?;
            Some((still(l.level, Vec3::ZERO), k))
        });
        let lines = land.lines.iter().filter(|l| l.river.is_some());
        let rivers = lines.zip(&self.rivers).enumerate().filter_map(|(k, (l, (d, _)))| {
            let n = l.way.within(at, l.widest * 0.5)?;
            let s = l.way.at(n.s);
            let dir = s.dir.xz().normalize_or_zero() * d.flow;
            let wet = n.away <= s.width * 0.5 && s.grade > -FALL;
            wet.then(|| (still(s.pos.y, Vec3::new(dir.x, 0.0, dir.y)), self.lakes.len() + k))
        });
        let far = |w: &(Surface, usize)| apart(w.0.y, p.y);
        lake.into_iter().chain(rivers).min_by(|a, b| far(a).total_cmp(&far(b)))
    }
    /// Alles Wasser um diese Stellen, jedes nur einmal: Beim geteilten Bildschirm sind es mehrere Kameras
    pub fn near(&self, eyes: &[Vec2]) -> Vec<WaterDesc> {
        let mut out = vec![];
        for d in &self.lakes {
            let (mid, half) = (Vec2::new(d.pos.x, d.pos.z), Vec2::from(d.size) * 0.5);
            let part = |c: &Vec2| ((mid - half).max(*c - REACH), (mid + half).min(*c + REACH));
            let all = eyes.iter().map(part).filter(|(a, b)| a.cmplt(*b).all());
            let (a, b) = all.fold((Vec2::MAX, Vec2::MIN), |o, p| (o.0.min(p.0), o.1.max(p.1)));
            if a.cmplt(b).all() {
                let mid = (a + b) * 0.5;
                out.push(WaterDesc { pos: Vec3::new(mid.x, d.pos.y, mid.y), size: (b - a).into(), ..d.clone() });
            }
        }
        for (d, clock) in &self.rivers {
            let inside = |p: &[f32; 4]| {
                let close = |c: &Vec2| (Vec2::new(p[0], p[2]) - *c).abs().max_element() < REACH;
                eyes.iter().any(close)
            };
            let mut at = 0;
            for part in d.path.chunk_by(|a, b| inside(a) == inside(b)) {
                let (from, to) = (at, at + part.len());
                at = to;
                if !inside(&part[0]) {
                    continue;
                }
                let (from, to) = (from.saturating_sub(1), (to + 1).min(d.path.len()));
                if to - from >= 2 {
                    let path = d.path[from..to].to_vec();
                    out.push(WaterDesc { path, begin: clock.get(from).copied().unwrap_or(0.0), ..d.clone() });
                }
            }
        }
        if let (Some(d), Some(c)) = (&self.sea, eyes.first()) {
            out.push(WaterDesc { pos: Vec3::new(c.x, d.pos.y, c.y), ..d.clone() });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_land::{LandDesc, Sources};

    #[test]
    fn a_land_knows_its_water_without_a_camera() {
        let text = "size = 1024\nbase = 40\n\
            [[layer]]\nkind = \"tilt\"\nangle = 180\nheight = 60\n\
            [[layer]]\nkind = \"lake\"\nname = \"tarn\"\nat = [250, 0]\nradius = 60\ndepth = 6\n\
            [[layer]]\nkind = \"river\"\nname = \"brook\"\nfrom = [-200, -380]\nwidth = [6, 9]\n\
            water = { flow = 2 }\n";
        let d = LandDesc::parse(&[("a.toml".into(), text.into())]).unwrap();
        let land = Land::new(d, &Sources { read: &|_| anyhow::bail!("none"), keep: None }).unwrap();
        let w = Waters::new(&land).unwrap();
        let level = land.lakes[0].level;
        let name = |k: usize| w.every().nth(k).unwrap().name.as_str();
        let (s, k) = w.at(&land, Vec3::new(250.0, level, 0.0)).unwrap();
        assert!(name(k) == "tarn" && s.y == level && s.flow == Vec3::ZERO);
        let brook = land.line("brook").unwrap();
        let calm = brook.way.points().find(|p| p.grade.abs() < 0.3 && land.lake_at(p.pos.xz()).is_none()).unwrap();
        let (s, k) = w.at(&land, calm.pos).unwrap();
        assert!(name(k) == "brook" && (s.y - calm.pos.y).abs() < 0.3, "{s:?} {calm:?}");
        assert!((s.flow.length() - 2.0).abs() < 1e-3 && s.flow.dot(calm.dir) > 1.0, "{s:?} {calm:?}");
    }
}
