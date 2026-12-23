//! Ein Land ausrechnen.
use super::{Land, Sources, Use, beyond::beyond, cache, lake_near, maps};
use crate::{
    desc::{LandDesc, LayerDesc, LayerKind, SplineDesc, SplineKind},
    field::{Field, distance},
    image::Heights,
    line::{Line, River},
    mask::{Mask, Setting},
    shape::{self, Form, Lake},
    volume::Volume,
    way::Way,
};
use anyhow::{Context, Result, ensure};
use glam::Vec2;

/// Was das Raster ergibt. Das hebt der Zwischenspeicher auf
pub(super) struct Whole {
    pub field: Field,
    pub shore: Option<Field>,
    /// Bis zum Horizont, grob
    pub far: Option<Field>,
    pub lakes: Vec<Lake>,
    pub rivers: Vec<Line>,
    pub notes: Vec<String>,
}
/// Seen merken sich ihre Punkte, bis der Abstand zum Ufer daraus wird
struct Marks {
    v: Vec<u8>,
    lakes: Vec<Lake>,
    shore: Option<Field>,
}

impl Land {
    pub fn new(desc: LandDesc, from: &Sources) -> Result<Self> {
        desc.check()?;
        let on: Vec<(usize, &LayerDesc)> = desc.layer.iter().enumerate().filter(|l| !l.1.off).collect();
        let split = split(&on);
        // Linien liegen zuerst flach da: Für Abstände genügt das
        let mut lines = vec![];
        for s in desc.spline.iter().filter(|s| !s.off) {
            lines.push(Line::new(&s.name, s.kind, Way::new(s, |_, _| 0.0)?, s.clone()));
        }
        let image = |d: &LayerDesc| Heights::new(d, desc.size, &(from.read)(&d.file)?);
        let hash = cache::hash(&desc, on[..split].last().map_or(0, |l| l.0 + 1), from)?;
        let mut late = vec![];
        let mut early = vec![];
        let whole = match from.keep.and_then(|c| cache::load(c, hash)) {
            Some(w) => {
                // Die Formen vor dem Raster braucht noch, was außerhalb liegt
                let all: Vec<Line> = lines.iter().chain(&w.rivers).cloned().collect();
                let names: Vec<String> = w.lakes.iter().map(|l| l.name.clone()).collect();
                for (i, d) in on[..split].iter().filter(|l| !l.1.kind.whole()) {
                    let h = |p: Vec2| w.field.linear(p);
                    early.push(form(&desc, *i, d, &all, &names, &h, &image)?);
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
            notes: whole.notes,
        };
        land.maps = maps::make(&land);
        land.lay_lines()?;
        for (i, g) in land.desc.ground.iter().enumerate() {
            let m = land.mask(&g.place, 700 + i as u32).with_context(|| format!("[[ground]] '{}'", g.name))?;
            land.grounds.push(m);
        }
        for (i, r) in land.desc.region.iter().enumerate() {
            let m = land.mask(&r.place, 800 + i as u32).with_context(|| format!("[[region]] '{}'", r.name))?;
            land.regions.push(m);
        }
        for (i, v) in land.desc.volume.iter().enumerate().filter(|v| !v.1.off) {
            let one = Volume::new(v, land.desc.seed.wrapping_add(900 + i as u32), |p| land.height(p, 1.0, Use::Walk))?;
            land.volumes.push(one);
        }
        Ok(land)
    }
    /// Jetzt steht der Boden: Straßen bekommen ihre Höhe, jede kennt die vor ihr
    fn lay_lines(&mut self) -> Result<()> {
        let count = self.lines.iter().filter(|l| l.river.is_none()).count();
        let ready: Vec<Line> = self.lines.drain(..count).collect();
        // Während eine entsteht, liegen nur die fertigen da
        let rivers = std::mem::take(&mut self.lines);
        self.lines = rivers.clone();
        let mut done: Vec<Line> = vec![];
        for l in ready {
            let over = |p: Vec2| self.water(p).or_else(|| self.water_beside(p));
            let ground = |x: f32, z: f32| {
                let p = Vec2::new(x, z);
                let h = self.height(p, 0.5, Use::Walk);
                match over(p) {
                    // Brücken bleiben über dem Wasser
                    Some(w) if l.desc.shape() > 0.0 => h.max(w + 1.4),
                    _ => h,
                }
            };
            let way = Way::new(&l.desc, ground)?;
            let mut l = Line::new(&l.name, l.kind, way, l.desc);
            if l.desc.shape() > 0.0 {
                l.bridges = bridges(&l.way, |p| over(p).is_some_and(|w| self.height(p, 0.5, Use::Walk) < w + 0.1));
            }
            done.push(l);
            self.lines = done.iter().chain(&rivers).cloned().collect();
        }
        Ok(())
    }
    /// Wasser knapp neben einer Stelle: Brücken reichen etwas weiter als der Fluss
    fn water_beside(&self, p: Vec2) -> Option<f32> {
        [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].iter().find_map(|d| self.water(p + *d * 1.5))
    }
}
/// So viele Schichten gehören auf das Raster: bis zur letzten, die es braucht oder nach dem Gefälle davor fragt
fn split(on: &[(usize, &LayerDesc)]) -> usize {
    let whole = on.iter().rposition(|l| l.1.kind.whole()).map_or(0, |i| i + 1);
    let asks = on.iter().rposition(|l| {
        let w = &l.1.place;
        w.slope.is_some() || w.moist.is_some() || w.light.is_some() || w.curve.is_some() || w.faces.is_some()
    });
    whole.max(asks.unwrap_or(0))
}
fn form(
    d: &LandDesc,
    i: usize,
    l: &LayerDesc,
    lines: &[Line],
    lakes: &[String],
    height: &dyn Fn(Vec2) -> f32,
    image: &dyn Fn(&LayerDesc) -> Result<Heights>,
) -> Result<Form> {
    let seed = l.seed.unwrap_or(d.seed.wrapping_mul(1_000_003).wrapping_add(i as u32 * 7919));
    let what = || format!("[[layer]] no. {} '{}' ({:?})", i + 1, l.name, l.kind);
    let mask = Mask::new(&l.place, lines, lakes, seed).with_context(what)?;
    Form::new(l, mask, seed, &shape::Ground { size: d.size, sea: d.sea, height, image }).with_context(what)
}
/// Alles, was das ganze Land braucht
fn grid(
    d: &LandDesc,
    on: &[(usize, &LayerDesc)],
    flat: &[Line],
    image: &dyn Fn(&LayerDesc) -> Result<Heights>,
    early: &mut Vec<Form>,
) -> Result<Whole> {
    let mut f = Field::around(d.size, d.grid());
    f.v.fill(d.base);
    let mut lines = flat.to_vec();
    let mut m = Marks { v: vec![], lakes: vec![], shore: None };
    let mut notes = vec![];
    for (i, l) in on {
        let what = || format!("[[layer]] no. {} '{}' ({:?})", i + 1, l.name, l.kind);
        let names: Vec<String> = m.lakes.iter().map(|l| l.name.clone()).collect();
        let old = f.clone();
        let facts = l.place.moist.is_some() || l.place.light.is_some() || l.place.curve.is_some();
        let maps = facts.then(|| maps::of(&f, &lines, m.shore.as_ref()));
        // Nach dem Gefälle des Hangs fragen, nicht nach dem jeder Rinne darin
        let calm = (l.place.slope.is_some() || l.place.faces.is_some()).then(|| old.blurred(2, 2));
        let field = Some(calm.as_ref().unwrap_or(&old));
        let set = Setting { lines: &lines, lakes: m.shore.as_ref(), sea: d.sea, field, maps: maps.as_ref() };
        if !l.kind.whole() {
            let form = form(d, *i, l, &lines, &names, &|p| old.linear(p), image)?;
            if form.shapes() {
                f.fill(|p, h| form.apply(p, h, old.step, &set));
            }
            early.push(form);
            continue;
        }
        let seed = l.seed.unwrap_or(d.seed.wrapping_add(*i as u32 * 7919));
        let mask = Mask::new(&l.place, &lines, &names, seed).with_context(what)?;
        let weights = (!mask.everywhere() || l.strength != 1.0).then(|| {
            let mut w = old.like(old.v.clone());
            w.fill(|p, h| mask.weight(p, &set.facts(p, h), &set) * l.strength);
            w
        });
        match l.kind {
            LayerKind::River => {
                let level = |p: Vec2| {
                    m.shore.as_ref().filter(|s| s.linear(p) < 1.0).and_then(|_| lake_near(&m.lakes, p)).map(|l| l.level)
                };
                let ends =
                    shape::Ends { sea: d.sea, shore: m.shore.as_ref(), level: &level, rivers: &lines[flat.len()..] };
                let way = shape::route(&f, l, &ends, seed).with_context(what)?;
                let r = River { depth: l.depth.unwrap_or(1.2), valley: l.valley.unwrap_or(20.0), layer: *i };
                let shore = m.shore.as_ref();
                f.fill(|p, h| shape::carve(p, h, &way, &r, true, shore.map_or(f32::MAX, |s| s.linear(p))));
                // Sein Ufer darf das Bett dessen nicht verschütten, in den er mündet
                for (o, r) in lines[flat.len()..].iter().filter_map(|o| Some((o, o.river.as_ref()?))) {
                    f.fill(|p, h| shape::carve(p, h, &o.way, r, false, f32::MAX));
                }
                note_cut(&way, &old, &l.name, &mut notes);
                let mut line = Line::new(&l.name, SplineKind::River, way, SplineDesc::default());
                line.river = Some(r);
                lines.push(line);
            }
            LayerKind::Lake => {
                m.v.resize(f.v.len(), 0);
                let id = m.lakes.len() as u8 + 1;
                ensure!(id < 255, "more than 254 lakes");
                let lake = shape::fill(&mut f, l, *i, &mut m.v, id).with_context(what)?;
                m.lakes.push(lake);
                m.shore = Some(shore(&f, &m.v));
            }
            _ => {
                rain(&mut f, l, d, seed, weights.as_ref());
            }
        }
    }
    let set = Setting { lines: &lines, lakes: m.shore.as_ref(), sea: d.sea, field: None, maps: None };
    let far = beyond(d, on, early, &set);
    let rivers = lines.split_off(flat.len());
    Ok(Whole { field: f, shore: m.shore, far, lakes: m.lakes, rivers, notes })
}
/// Schichten, die das ganze Raster auf einmal ändern
fn rain(f: &mut Field, l: &LayerDesc, d: &LandDesc, seed: u32, mask: Option<&Field>) {
    let sea = d.sea.unwrap_or(f32::MIN);
    match l.kind {
        LayerKind::Erosion => {
            let (amount, rock) = (l.amount.unwrap_or(1.0), l.rock.unwrap_or(0.4));
            let size = l.size.unwrap_or(shape::GULLY);
            *f = shape::Streams { amount, rock, size, sea, mask }.run(f);
            let per_cell = l.fine.unwrap_or(1.0) * 0.9;
            shape::Drops { per_cell, rock, sea, seed, mask }.run(f);
        }
        LayerKind::Slump => {
            let rounds = (60.0 / f.step).clamp(12.0, 80.0) as usize;
            shape::slump(f, l.angle.unwrap_or(38.0), l.amount.unwrap_or(1.0), rounds, mask);
        }
        _ => {
            let r = (l.radius.unwrap_or(12.0) / f.step / 1.7).round().max(1.0) as usize;
            let soft = f.blurred(r, 3);
            f.fill(|p, h| {
                let k = mask.map_or(1.0, |m| m.linear(p)).clamp(0.0, 1.0);
                h + (soft.linear(p) - h) * k
            });
        }
    }
}
/// Abstand zum Ufer, im See negativ
fn shore(f: &Field, mark: &[u8]) -> Field {
    let mut out = distance(f, |i| mark[i] != 0);
    let deep = distance(f, |i| mark[i] == 0);
    // Das Ufer liegt zwischen den Punkten
    out.v.iter_mut().zip(&deep.v).for_each(|(a, b)| *a = if *a > 0.0 { *a - f.step * 0.5 } else { f.step * 0.5 - *b });
    out
}
/// Strecken über Wasser, an beiden Enden etwas länger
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
fn note_cut(way: &Way, f: &Field, name: &str, notes: &mut Vec<String>) {
    let deep = |s: &crate::way::Spot| f.linear(Vec2::new(s.pos.x, s.pos.z)) - s.pos.y;
    let Some(worst) = way.points().step_by(8).max_by(|a, b| deep(a).total_cmp(&deep(b))) else { return };
    if deep(&worst) > 25.0 {
        notes.push(format!(
            "river '{name}' cuts {:.0} m deep through a ridge at {:.0} {:.0}. A point in 'via' leads it around",
            deep(&worst),
            worst.pos.x,
            worst.pos.z
        ));
    }
}
