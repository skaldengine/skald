//! Wo passt etwas Ebenes hin: ein Dorf, ein Lager, eine Arena?
use crate::{
    land::{Land, Use},
    noise::smooth,
};
use glam::Vec2;
use rayon::prelude::*;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Flat {
    pub at: [f32; 2],
    pub height: f32,
    /// Höhenunterschied auf der Fläche in Metern
    pub uneven: f32,
    /// Meter bis zum nächsten Wasser und zur nächsten Straße, −1 = weit weg
    pub water: f32,
    pub road: f32,
    /// Überblick: mittlere Höhe gegenüber dem Land im Umkreis von 300 m
    pub above: f32,
}
/// Die besten Plätze dieser Größe, bester zuerst. Eben zählt am meisten, dann Wasser und Straße in der Nähe
pub fn flat(l: &Land, wide: f32, deep: f32, count: usize) -> Vec<Flat> {
    let half = l.desc.size * 0.5 - wide.max(deep);
    let step = (wide.min(deep) * 0.5).max(l.desc.size / 220.0);
    let n = (half * 2.0 / step).max(1.0) as usize;
    let mut all: Vec<(f32, Flat)> = (0..n * n)
        .into_par_iter()
        .filter_map(|k| {
            let p = Vec2::splat(-half) + Vec2::new((k % n) as f32, (k / n) as f32) * step;
            let one = |i: usize, j: usize| {
                let q = p + Vec2::new((i as f32 / 4.0 - 0.5) * wide, (j as f32 / 4.0 - 0.5) * deep);
                (q, l.height(q, 2.0, Use::Walk))
            };
            let spots: Vec<(Vec2, f32)> = (0..25).map(|k| one(k % 5, k / 5)).collect();
            if spots.iter().any(|(q, h)| l.water(*q).is_some_and(|w| w > h - 0.3)) {
                return None;
            }
            let (lo, hi) = spots.iter().fold((f32::MAX, f32::MIN), |a, s| (a.0.min(s.1), a.1.max(s.1)));
            let mid = spots.iter().map(|s| s.1).sum::<f32>() / 25.0;
            let near = |river: bool| {
                let of = |l: &crate::Line| l.way.within(p, 600.0).map(|n| n.away - l.widest * 0.5);
                let all = l.lines.iter().filter(|l| if river { l.river.is_some() } else { l.is("road") });
                all.filter_map(of).fold(f32::MAX, f32::min)
            };
            let water = near(true).min(l.shore.as_ref().map_or(f32::MAX, |s| s.linear(p)));
            let road = near(false);
            if road < wide.max(deep) * 0.5 {
                return None;
            }
            let above = mid - l.calm(p, 300.0);
            let steep = (hi - lo) / wide.max(deep);
            let score = steep * 30.0 + smooth(60.0, 500.0, water) + smooth(60.0, 500.0, road) * 0.6
                - (above * 0.01).clamp(-0.3, 0.6);
            let d = |v: f32| if v > 600.0 { -1.0 } else { v.max(0.0).round() };
            Some((
                score,
                Flat {
                    at: p.round().to_array(),
                    height: (mid * 10.0).round() / 10.0,
                    uneven: ((hi - lo) * 10.0).round() / 10.0,
                    water: d(water),
                    road: d(road),
                    above: above.round(),
                },
            ))
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Flat> = vec![];
    for (_, f) in all {
        // Nicht zehnmal derselbe Platz
        if out.iter().all(|o| Vec2::from(o.at).distance(f.at.into()) > wide.max(deep) * 2.0) {
            out.push(f);
            if out.len() == count {
                break;
            }
        }
    }
    out
}
