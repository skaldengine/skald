use super::{
    Land, Sources, Use, cache,
    grid::{Whole, form, grid, split},
    maps,
    scout::{Found, scout},
    trail::join,
};
use crate::{
    desc::{LandDesc, LayerDesc, SplineDesc},
    image::Heights,
    line::Line,
    shape,
    spread::Spread,
    volume::{Volume, gather},
    way::Way,
};
use anyhow::{Context, Result};
use glam::Vec2;
use rayon::prelude::*;

impl Land {
    pub fn new(desc: LandDesc, from: &Sources) -> Result<Self> {
        Self::after(desc, from, None)
    }
    pub fn after(desc: LandDesc, from: &Sources, old: Option<&Self>) -> Result<Self> {
        desc.check()?;
        let found = scout(&desc, from)?;
        Self::build(desc, from, found, old)
    }
    pub(super) fn build(desc: LandDesc, from: &Sources, found: Found, old: Option<&Self>) -> Result<Self> {
        let on: Vec<(usize, &LayerDesc)> = desc.layer.iter().enumerate().filter(|l| !l.1.off).collect();
        let split = split(&on);
        let ways: Vec<&SplineDesc> = desc.spline.iter().filter(|s| !s.off).collect();
        let draw = |s: &&SplineDesc| {
            let knots = s.knots()?;
            let knots = found.roads.get(&s.name).map_or_else(|| knots.clone(), |runs| join(s, &knots, runs));
            Ok(Line::new(&s.name, s.kind, Way::flat(s, &knots)?, (*s).clone()))
        };
        let lines: Vec<Result<Line>> = ways.par_iter().map(draw).collect();
        let mut lines = lines.into_iter().collect::<Result<Vec<Line>>>()?;
        let roads = lines.len();
        let image = |d: &LayerDesc| Heights::new(d, desc.size, &(from.read)(&d.file)?);
        let hash = cache::hash(&desc, on[..split].last().map_or(0, |l| l.0 + 1), from, &found.file)?;
        let print = Self::soil_print(&desc, &on[split..], from, hash, &found.file)?;
        let mut early = vec![];
        let known = old.filter(|o| o.hash == hash).map(Whole::of);
        let known = known.or_else(|| from.keep.and_then(|c| cache::load(c, hash)));
        let again = known.is_some();
        let whole = match known {
            Some(w) => w,
            None => {
                let w = grid(&desc, &on[..split], &lines, &image, &mut early)?;
                if let Some(c) = from.keep {
                    cache::save(c, hash, &w);
                }
                w
            }
        };
        lines.extend(whole.rivers);
        if again {
            let ahead = on[..split].iter().filter(|l| !l.1.kind.whole());
            for ((i, d), level) in ahead.zip(&whole.levels) {
                let sooner = |l: &&Line| l.river.is_some_and(|r| r.layer < *i);
                let known = roads + lines[roads..].iter().take_while(sooner).count();
                let lakes = whole.lakes.iter().filter(|l| l.layer < *i).map(|l| l.name.clone());
                early.push(form(&desc, *i, d, &lines[..known], &lakes.collect::<Vec<_>>(), &|_| *level, &image)?);
            }
        }
        let names: Vec<String> = whole.lakes.iter().map(|l| l.name.clone()).collect();
        let mut late = vec![];
        for (i, d) in &on[split..] {
            let h = |p: Vec2| whole.field.linear(p);
            late.push(form(&desc, *i, d, &lines, &names, &h, &image)?);
        }
        let streams = lines.iter().enumerate().skip(roads);
        let streams = streams.filter_map(|(i, l)| Some((i, &l.way, shape::reach(l, l.river.as_ref()?, false))));
        let streams = Spread::of(streams);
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
            roads,
            laid: Spread::default(),
            rests: Spread::default(),
            streams,
            near: vec![],
            verge: 0.0,
            print,
            prints: vec![],
            again: 0,
            runs: found.roads,
            ahead: found.file,
            notes: whole.notes,
            took: whole.took,
        };
        land.maps = match old.filter(|o| o.print == print) {
            Some(o) => maps::bare_of(&o.maps),
            None => maps::make(&land),
        };
        land.lay_lines(from, old)?;
        land.sort_lines();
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
}
