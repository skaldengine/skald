//! Die Schichten, die das ganze Land auf einmal brauchen, auf seinem Raster ausrechnen.
use super::{beyond::beyond, lake_near, maps};
use crate::{
    desc::{LandDesc, LayerDesc, LayerKind},
    field::{Field, distance},
    image::Heights,
    line::{Line, River},
    mask::{Known, Mask, Setting},
    shape::{self, Form, Lake},
    way::Way,
};
use anyhow::{Context, Result, ensure};
use glam::Vec2;
use std::time::Instant;

/// Was das Raster ergibt. Das hebt der Zwischenspeicher auf
pub(super) struct Whole {
    pub field: Field,
    pub shore: Option<Field>,
    /// Bis zum Horizont, grob
    pub far: Option<Field>,
    pub lakes: Vec<Lake>,
    pub rivers: Vec<Line>,
    /// Zu jeder Schicht, die an jeder Stelle für sich gilt, siehe [`Form::level`]
    pub levels: Vec<f32>,
    pub notes: Vec<String>,
    /// Sekunden je Schicht
    pub took: Vec<(String, f32)>,
}
/// Seen merken sich ihre Punkte, bis der Abstand zum Ufer daraus wird
struct Marks {
    v: Vec<u8>,
    lakes: Vec<Lake>,
    shore: Option<Field>,
}

/// So viele Schichten gehören auf das Raster: bis zur letzten, die es braucht oder nach dem Gefälle davor fragt
pub(super) fn split(on: &[(usize, &LayerDesc)]) -> usize {
    let whole = on.iter().rposition(|l| l.1.kind.whole()).map_or(0, |i| i + 1);
    let asks = on.iter().rposition(|l| {
        let w = &l.1.place;
        l.1.kind.leans()
            || w.slope.is_some()
            || w.moist.is_some()
            || w.light.is_some()
            || w.curve.is_some()
            || w.faces.is_some()
    });
    whole.max(asks.unwrap_or(0))
}
pub(super) fn form(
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
    let mask = Mask::new(&l.place, &Known { lines, lakes, volumes: None }, seed).with_context(what)?;
    Form::new(l, mask, seed, &shape::Ground { size: d.size, sea: d.sea, height, image }).with_context(what)
}
/// Alles, was das ganze Land braucht
pub(super) fn grid(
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
    let mut took = vec![];
    for (i, l) in on {
        let began = Instant::now();
        let done = |took: &mut Vec<_>| took.push((l.name.clone(), began.elapsed().as_secs_f32()));
        let what = || format!("[[layer]] no. {} '{}' ({:?})", i + 1, l.name, l.kind);
        let names: Vec<String> = m.lakes.iter().map(|l| l.name.clone()).collect();
        let old = f.clone();
        let facts = l.place.moist.is_some() || l.place.light.is_some() || l.place.curve.is_some();
        let maps = facts.then(|| maps::of(&f, &lines, m.shore.as_ref()));
        // Nach dem Gefälle des Hangs fragen, nicht nach dem jeder Rinne darin
        let calm = (l.place.slope.is_some() || l.place.faces.is_some()).then(|| old.blurred(2, 2));
        let field = Some(calm.as_ref().unwrap_or(&old));
        let lakes = m.shore.as_ref();
        let set = Setting { lines: &lines, lakes, sea: d.sea, field, far: None, maps: maps.as_ref(), volumes: &[] };
        if !l.kind.whole() {
            let form = form(d, *i, l, &lines, &names, &|p| old.linear(p), image)?;
            if form.shapes() {
                f.fill(|p, h| form.apply(p, h, old.step, &set));
            }
            early.push(form);
            done(&mut took);
            continue;
        }
        let seed = l.seed.unwrap_or(d.seed.wrapping_add(*i as u32 * 7919));
        let known = Known { lines: &lines, lakes: &names, volumes: None };
        let mask = Mask::new(&l.place, &known, seed).with_context(what)?;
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
                note_cut(&way, &old, &l.name, &mut notes);
                let line = Line::river(&l.name, way, r);
                f.fill(|p, h| shape::carve(p, h, &line, &r, true, shore.map_or(f32::MAX, |s| s.linear(p))));
                // Sein Ufer darf das Bett dessen nicht verschütten, in den er mündet
                for (o, r) in lines[flat.len()..].iter().filter_map(|o| Some((o, o.river.as_ref()?))) {
                    f.fill(|p, h| shape::carve(p, h, o, r, false, f32::MAX));
                }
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
        done(&mut took);
    }
    let began = Instant::now();
    let lakes = m.shore.as_ref();
    let set = Setting { lines: &lines, lakes, sea: d.sea, field: None, far: None, maps: None, volumes: &[] };
    let far = beyond(d, on, early, &set);
    took.push(("horizon".into(), began.elapsed().as_secs_f32()));
    let rivers = lines.split_off(flat.len());
    let levels = early.iter().map(Form::level).collect();
    Ok(Whole { field: f, shore: m.shore, far, lakes: m.lakes, rivers, levels, notes, took })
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
