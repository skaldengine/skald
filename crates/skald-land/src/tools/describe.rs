//! Ein Land in Worten und Zahlen.
use super::flat::{Flat, flat};
use crate::{
    flora::Flora,
    land::{Land, Use},
    line::Line,
    way::Spot,
};
use glam::{Vec2, Vec3Swizzles};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub struct Report {
    pub size: f32,
    pub lowest: Place,
    pub highest: Place,
    /// Anteile der Fläche nach Steilheit
    pub slopes: BTreeMap<&'static str, f32>,
    pub ground: BTreeMap<String, f32>,
    pub water_share: f32,
    pub rivers: Vec<RiverNote>,
    pub lakes: Vec<LakeNote>,
    pub ways: Vec<WayNote>,
    /// Pflanzen auf dem ganzen Land, geschätzt
    pub plants: BTreeMap<String, u64>,
    pub flat_places: Vec<Flat>,
    /// Stellen mit weiter Aussicht
    pub views: Vec<Place>,
    pub problems: Vec<String>,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Place {
    pub at: [f32; 2],
    pub height: f32,
}
#[derive(Debug, Serialize)]
pub struct RiverNote {
    pub name: String,
    pub length: f32,
    pub from: Place,
    pub to: Place,
    /// Stellen, an denen er mehr als drei Meter auf zwölf fällt
    pub falls: Vec<Place>,
}
#[derive(Debug, Serialize)]
pub struct LakeNote {
    pub name: String,
    pub at: [f32; 2],
    pub level: f32,
    pub deepest: f32,
    /// Hektar
    pub area: f32,
}
#[derive(Debug, Serialize)]
pub struct WayNote {
    pub name: String,
    pub kind: &'static str,
    pub length: f32,
    /// Prozent
    pub steepest: f32,
    /// Radius in Metern
    pub tightest_bend: f32,
    pub climbs: f32,
    pub bridges: Vec<[f32; 2]>,
}
fn tidy(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}
fn place(p: Vec2, h: f32) -> Place {
    Place { at: p.round().to_array(), height: tidy(h) }
}

pub fn describe(l: &Land, flora: Option<&Flora>) -> Report {
    let n = 257usize;
    let step = l.desc.size / (n - 1) as f32;
    let at = |k: usize| Vec2::new((k % n) as f32, (k / n) as f32) * step - l.desc.size * 0.5;
    let all: Vec<_> = (0..n * n)
        .into_par_iter()
        .map(|k| {
            let p = at(k);
            let f = l.quick(p);
            let wet = l.water(p).is_some_and(|w| w > f.height);
            let grow = |i: usize| flora.map_or(0.0, |v| if wet { 0.0 } else { v.chance(l, i, p, &f) });
            (f, wet, l.paint(p, &f, step), (0..flora.map_or(0, |f| f.kinds.len())).map(grow).collect::<Vec<f32>>())
        })
        .collect();
    let by = |k: &usize| all[*k].0.height;
    let low = (0..all.len()).min_by(|a, b| by(a).total_cmp(&by(b))).unwrap_or(0);
    let high = (0..all.len()).max_by(|a, b| by(a).total_cmp(&by(b))).unwrap_or(0);
    let share = |f: &dyn Fn(usize) -> bool| {
        tidy((0..all.len()).filter(|k| f(*k)).count() as f32 / all.len() as f32 * 100.0) / 100.0
    };
    let steep = |a: f32, b: f32| share(&|k| (a..b).contains(&all[k].0.slope));
    let mut ground = BTreeMap::new();
    for (i, g) in l.desc.ground.iter().enumerate() {
        let sum: f32 = all.iter().map(|a| a.2[i]).sum();
        ground.insert(g.name.clone(), tidy(sum / all.len() as f32 * 1000.0) / 1000.0);
    }
    let mut plants = BTreeMap::new();
    if let Some(f) = flora {
        for (i, k) in f.kinds.iter().enumerate() {
            let sum: f64 = all.iter().map(|a| a.3[i] as f64).sum();
            // Begleiter wachsen nur um ihre Eltern: grob nach deren Zahl
            let cells = (l.desc.size / k.desc.spacing) as f64;
            let mut count = sum / all.len() as f64 * cells * cells;
            if !k.desc.of.is_empty() {
                let parents = plants.get(&k.desc.of).copied().unwrap_or(0) as f64;
                let ring = (k.desc.within[1].powi(2) - k.desc.within[0].powi(2)) as f64 * std::f64::consts::PI;
                count = count.min(parents * ring / (k.desc.spacing as f64).powi(2));
            }
            plants.insert(k.desc.name.clone(), (count * 0.85) as u64);
        }
    }
    let mut problems = l.notes.clone();
    problems.extend(odd(l, flora, &plants, &ground));
    Report {
        size: l.desc.size,
        lowest: place(at(low), by(&low)),
        highest: place(at(high), by(&high)),
        slopes: BTreeMap::from([
            ("0-10 flat", steep(0.0, 10.0)),
            ("10-25 walk", steep(10.0, 25.0)),
            ("25-40 steep", steep(25.0, 40.0)),
            ("40+ rock", steep(40.0, 91.0)),
        ]),
        ground,
        water_share: share(&|k| all[k].1),
        rivers: l.lines.iter().filter(|l| l.river.is_some()).map(river).collect(),
        lakes: l
            .lakes
            .iter()
            .map(|k| LakeNote {
                name: k.name.clone(),
                at: ((k.lo + k.hi) * 0.5).round().to_array(),
                level: tidy(k.level),
                deepest: tidy(k.deepest),
                area: tidy(k.area / 10_000.0),
            })
            .collect(),
        ways: l.lines.iter().filter(|l| l.river.is_none()).map(way).collect(),
        plants,
        flat_places: flat(l, 60.0, 60.0, 4),
        views: views(l, &all.iter().map(|a| a.0.height).collect::<Vec<_>>(), n, &at),
        problems,
    }
}
fn river(l: &Line) -> RiverNote {
    let p: Vec<Spot> = l.way.points().step_by(4).collect();
    let mut falls: Vec<Place> = vec![];
    for w in p.windows(7) {
        let q = w[3].pos.xz();
        if w[0].pos.y - w[6].pos.y > 3.0 && falls.last().is_none_or(|f| Vec2::from(f.at).distance(q) > 30.0) {
            falls.push(place(q, w[0].pos.y));
        }
    }
    let end = |s: &Spot| place(s.pos.xz(), s.pos.y);
    RiverNote {
        name: l.name.clone(),
        length: l.way.length().round(),
        from: end(&p[0]),
        to: end(&p[p.len() - 1]),
        falls,
    }
}
fn way(l: &Line) -> WayNote {
    let p: Vec<Spot> = l.way.points().step_by(4).collect();
    let most = |f: &dyn Fn(&Spot) -> f32| p.iter().map(f).fold(0.0, f32::max);
    WayNote {
        name: l.name.clone(),
        kind: l.kind.word(),
        length: l.way.length().round(),
        steepest: tidy(most(&|s| s.grade.abs()) * 100.0),
        tightest_bend: (1.0 / most(&|s| s.curve.abs()).max(1e-4)).round(),
        climbs: p.windows(2).map(|w| (w[1].pos.y - w[0].pos.y).max(0.0)).sum::<f32>().round(),
        bridges: l.bridges.iter().map(|b| b.map(f32::round)).collect(),
    }
}
/// Hohe Punkte, die ihre Umgebung überragen und nicht nebeneinander liegen
fn views(l: &Land, h: &[f32], n: usize, at: &dyn Fn(usize) -> Vec2) -> Vec<Place> {
    let mut all: Vec<(f32, usize)> = (0..h.len())
        .filter(|k| (8..n - 8).contains(&(k % n)) && (8..n - 8).contains(&(k / n)))
        .map(|k| {
            let ring = (0..8).map(|a| {
                let d = Vec2::from_angle(a as f32 * 0.785) * 7.0;
                h[(k / n).saturating_add_signed(d.y as isize) * n + (k % n).saturating_add_signed(d.x as isize)]
            });
            (h[k] - ring.sum::<f32>() / 8.0, k)
        })
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out: Vec<Place> = vec![];
    for (_, k) in all {
        let p = at(k);
        if out.iter().all(|o| Vec2::from(o.at).distance(p) > l.desc.size * 0.15) {
            out.push(place(p, h[k]));
            if out.len() == 3 {
                break;
            }
        }
    }
    out
}
/// Was nach einem Fehler aussieht
fn odd(l: &Land, flora: Option<&Flora>, plants: &BTreeMap<String, u64>, ground: &BTreeMap<String, f32>) -> Vec<String> {
    let mut out = vec![];
    for g in l.desc.ground.iter().skip(1).filter(|g| ground.get(&g.name) == Some(&0.0)) {
        let painted =
            l.desc.spline.iter().any(|s| s.paint == g.name) || l.desc.layer.iter().any(|k| k.ground == g.name);
        if !painted {
            out.push(format!("ground '{}' appears nowhere. Its 'where' may be too strict", g.name));
        }
    }
    for (n, _) in plants.iter().filter(|p| *p.1 == 0) {
        out.push(format!("plant '{n}' grows nowhere. Its 'where' or 'ground' may be too strict"));
    }
    for line in l.lines.iter().filter(|l| l.river.is_none() && l.desc.shape() > 0.0) {
        let bank =
            |s: &Spot| (l.height(s.pos.xz() + s.right.xz() * (line.reach() + 1.0), 1.0, Use::Walk) - s.pos.y).abs();
        if let Some(s) =
            line.way.points().step_by(40).max_by(|a, b| bank(a).total_cmp(&bank(b))).filter(|s| bank(s) > 15.0)
        {
            out.push(format!(
                "{} '{}' cuts or fills {:.0} m at {:.0} {:.0}. Move its points along the slope, or allow more 'grade'",
                line.kind.word(),
                line.name,
                bank(&s),
                s.pos.x,
                s.pos.z
            ));
        }
        let half = line.widest * 0.5;
        if let Some(s) = line.way.points().find(|s| half > 0.5 && s.curve.abs() * half > 0.95) {
            out.push(format!(
                "{} '{}' bends tighter than it is wide at {:.0} {:.0}",
                line.kind.word(),
                line.name,
                s.pos.x,
                s.pos.z
            ));
        }
    }
    if flora.is_none() && !l.desc.biome.is_empty() {
        out.push("the plants could not be read".into());
    }
    out
}

/// Alles über eine Stelle
#[derive(Debug, Serialize)]
pub struct About {
    pub at: [f32; 2],
    pub height: f32,
    pub slope: f32,
    /// Himmelsrichtung, in die der Hang schaut, in Grad: 0 = Norden
    pub faces: f32,
    pub moist: f32,
    pub light: f32,
    pub curve: f32,
    pub cover: f32,
    pub water: Option<f32>,
    pub kind: String,
    pub ground: BTreeMap<String, f32>,
    pub regions: BTreeMap<String, f32>,
    /// Wie wahrscheinlich jede Art hier steht
    pub plants: BTreeMap<String, f32>,
    /// Nächste Linien: Meter vom Anfang, Meter zur Seite
    pub near: BTreeMap<String, [f32; 2]>,
}
pub fn about(l: &Land, flora: Option<&Flora>, p: Vec2) -> About {
    let f = l.facts(p);
    let w = l.paint(p, &f, 0.25);
    let hundredth = |v: f32| (v * 100.0).round() / 100.0;
    let name = |i: usize| l.desc.ground[i].name.clone();
    About {
        at: p.to_array(),
        height: hundredth(f.height),
        slope: tidy(f.slope),
        faces: f.down.x.atan2(-f.down.y).to_degrees().rem_euclid(360.0).round(),
        moist: hundredth(f.moist),
        light: hundredth(f.light),
        curve: hundredth(f.curve),
        cover: hundredth(f.cover),
        water: l.water(p).filter(|w| *w > f.height).map(hundredth),
        kind: l.kind_at(p).into(),
        ground: (0..l.desc.ground.len()).filter(|i| w[*i] > 0.005).map(|i| (name(i), hundredth(w[i]))).collect(),
        regions: l.regions(p).map(|(i, k)| (l.desc.region[i].name.clone(), hundredth(k))).collect(),
        plants: flora.map_or_else(BTreeMap::new, |v| {
            v.kinds.iter().enumerate().map(|(i, k)| (k.desc.name.clone(), hundredth(v.chance(l, i, p, &f)))).collect()
        }),
        near: l
            .lines
            .iter()
            .filter_map(|l| Some((l.name.clone(), l.way.within(p, 200.0)?)))
            .map(|(n, k)| (n, [tidy(k.s), tidy(k.side)]))
            .collect(),
    }
}
