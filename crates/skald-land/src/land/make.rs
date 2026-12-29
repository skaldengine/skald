use super::{
    Land, Sources, Use, cache,
    grid::{form, grid, split},
    maps,
    scout::{Found, scout},
    trail::join,
};
use crate::{
    desc::{LandDesc, LayerDesc},
    image::Heights,
    line::Line,
    volume::{Volume, gather},
    way::{Meet, Way},
};
use anyhow::{Context, Result};
use glam::Vec2;

impl Land {
    pub fn new(desc: LandDesc, from: &Sources) -> Result<Self> {
        desc.check()?;
        let found = scout(&desc, from)?;
        Self::build(desc, from, found)
    }
    pub(super) fn build(desc: LandDesc, from: &Sources, found: Found) -> Result<Self> {
        let on: Vec<(usize, &LayerDesc)> = desc.layer.iter().enumerate().filter(|l| !l.1.off).collect();
        let split = split(&on);
        let mut lines = vec![];
        for s in desc.spline.iter().filter(|s| !s.off) {
            let knots = s.knots()?;
            let knots = match found.roads.get(&s.name) {
                Some(runs) => join(s, &knots, runs),
                None => knots,
            };
            lines.push(Line::new(&s.name, s.kind, Way::through(s, &knots, |_, _| 0.0)?, s.clone()));
        }
        let image = |d: &LayerDesc| Heights::new(d, desc.size, &(from.read)(&d.file)?);
        let hash = cache::hash(&desc, on[..split].last().map_or(0, |l| l.0 + 1), from, &found.file)?;
        let mut late = vec![];
        let mut early = vec![];
        let whole = match from.keep.and_then(|c| cache::load(c, hash)) {
            Some(w) => {
                let ahead = on[..split].iter().filter(|l| !l.1.kind.whole());
                for ((i, d), level) in ahead.zip(&w.levels) {
                    let rivers = w.rivers.iter().filter(|r| r.river.is_some_and(|r| r.layer < *i));
                    let known: Vec<Line> = lines.iter().chain(rivers).cloned().collect();
                    let names: Vec<String> = w.lakes.iter().filter(|l| l.layer < *i).map(|l| l.name.clone()).collect();
                    early.push(form(&desc, *i, d, &known, &names, &|_| *level, &image)?);
                }
                w
            }
            None => {
                let w = grid(&desc, &on[..split], &lines, &image, &mut early)?;
                if let Some(c) = from.keep {
                    cache::save(c, hash, &w);
                }
                w
            }
        };
        lines.extend(whole.rivers);
        let names: Vec<String> = whole.lakes.iter().map(|l| l.name.clone()).collect();
        for (i, d) in &on[split..] {
            let h = |p: Vec2| whole.field.linear(p);
            late.push(form(&desc, *i, d, &lines, &names, &h, &image)?);
        }
        let mut land = Self {
            maps: maps::none(),
            desc,
            hash,
            field: whole.field,
            shore: whole.shore,
            far: whole.far,
            lakes: whole.lakes,
            lines,
            early,
            late,
            grounds: vec![],
            regions: vec![],
            volumes: vec![],
            kept: Some(&found.file).filter(|f| !f.is_empty()).cloned().into_iter().collect(),
            runs: found.roads,
            ahead: found.file,
            notes: whole.notes,
            took: whole.took,
        };
        land.maps = maps::make(&land);
        land.lay_lines(from)?;
        for (i, g) in land.desc.ground.iter().enumerate() {
            let m = land.mask(&g.place, 700 + i as u32).with_context(|| format!("[[ground]] '{}'", g.name))?;
            land.grounds.push(m);
        }
        for (i, r) in land.desc.region.iter().enumerate() {
            let m = land.mask(&r.place, 800 + i as u32).with_context(|| format!("[[region]] '{}'", r.name))?;
            land.regions.push(m);
        }
        for (i, v) in land.desc.volume.iter().enumerate().filter(|v| !v.1.off) {
            let one = Volume::new(v, land.desc.seed.wrapping_add(900 + i as u32), |p| land.height(p, 0.5, Use::Walk))?;
            land.volumes.push(one);
        }
        gather(&mut land.volumes);
        Ok(land)
    }
    fn lay_lines(&mut self, from: &Sources) -> Result<()> {
        let count = self.lines.iter().filter(|l| l.river.is_none()).count();
        let ready: Vec<Line> = self.lines[..count].to_vec();
        self.lines[..count].iter_mut().for_each(|l| l.desc.shape = Some(0.0));
        for (i, l) in ready.into_iter().enumerate() {
            let knots = self.trail(&l.desc, from)?;
            let over = |p: Vec2| self.water(p).or_else(|| self.water_beside(p));
            let ground = |x: f32, z: f32| {
                let p = Vec2::new(x, z);
                let h = self.height(p, 0.5, Use::Walk);
                match over(p) {
                    Some(w) if l.desc.shape() > 0.0 => h.max(w + 1.4),
                    _ => h,
                }
            };
            let mut way = Way::through(&l.desc, &knots, ground)?;
            let mut yields = vec![];
            if l.desc.shape() > 0.0 && knots.iter().all(|k| k.y.is_none()) {
                yields = self.meet(&mut way, l.desc.lift, i);
            }
            let mut l = Line { yields, ..Line::new(&l.name, l.kind, way, l.desc) };
            if l.desc.shape() > 0.0 {
                l.folds = l.turns_back();
                l.bridges = bridges(&l.way, |p| over(p).is_some_and(|w| self.height(p, 0.5, Use::Walk) < w + 0.1));
            }
            self.lines[i] = l;
        }
        Ok(())
    }
    fn meet(&self, way: &mut Way, lift: f32, count: usize) -> Vec<usize> {
        let (mut marks, mut yields) = (vec![], vec![]);
        let wide = |l: &&Line| l.desc.shape() > 0.0 && l.widest >= way.widest() * 0.5;
        for (i, l) in self.lines[..count].iter().enumerate().filter(|l| wide(&l.1)) {
            for m in way.meets(&l.way) {
                if !way.is_marked(&marks, m.s) {
                    marks.push(Meet { y: m.y - l.desc.lift + lift, ..m });
                    yields.push(i);
                }
            }
        }
        way.pull(&marks);
        yields.dedup();
        yields
    }
    fn water_beside(&self, p: Vec2) -> Option<f32> {
        [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].iter().find_map(|d| self.water(p + *d * 1.5))
    }
}
fn bridges(way: &Way, wet: impl Fn(Vec2) -> bool) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = vec![];
    let count = (way.length() / 1.0) as usize;
    for s in (0..=count).map(|k| k as f32) {
        let p = way.at(s);
        let side = Vec2::new(p.right.x, p.right.z) * p.width * 0.5;
        let at = Vec2::new(p.pos.x, p.pos.z);
        if [at, at + side, at - side].into_iter().any(&wet) {
            match out.last_mut() {
                Some(b) if s - b[1] < 8.0 => b[1] = s + 1.5,
                _ => out.push([(s - 1.5).max(0.0), s + 1.5]),
            }
        }
    }
    out
}
