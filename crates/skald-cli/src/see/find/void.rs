//! Löcher: Himmel, wo Boden sein sollte, und Modelle, in die man von hinten hineinsieht.
use super::{Finding, Ground, noise};
use crate::see::scan::Scan;
use skald_render::MaterialDesc;
use std::collections::BTreeMap;

pub fn holes(g: &Ground, s: &Scan, mats: &[(String, MaterialDesc)]) -> Vec<Finding> {
    let mut out = below(s);
    out.extend(inside(g, s, mats));
    out
}
/// Himmel unterhalb des Horizonts. Ohne Gelände endet die Welt gewollt irgendwo, dann zählt nur, was umschlossen ist
fn below(s: &Scan) -> Vec<Finding> {
    const LEAST: f32 = 0.0004;
    const DOWN: f32 = -0.06;
    let w = s.seen.w;
    let cells: Vec<bool> =
        (0..w * s.seen.h).map(|i| s.owner[i as usize] == 0 && s.seen.ray(i % w, i / w).y < DOWN).collect();
    let mut out = vec![];
    for r in noise::regions(&cells, w) {
        let share = s.share(r.n);
        if share < LEAST {
            continue;
        }
        let text = format!("{:.2} % of the picture looks through the ground into the sky", share * 100.0);
        let fix = "close the gap: enlarge the ground, move the edge of the world out of sight, or hide it".into();
        out.push(Finding::whole("hole", share, LEAST, text).seen(r.rect).fix(fix));
    }
    out
}
/// Rückseiten geschlossener Modelle
fn inside(g: &Ground, s: &Scan, mats: &[(String, MaterialDesc)]) -> Vec<Finding> {
    const LEAST: f32 = 0.002;
    const STEP: u32 = 8;
    let mut hits = BTreeMap::<u32, (u32, [u32; 4])>::new();
    let mut n = 0u32;
    for y in (STEP / 2..s.seen.h).step_by(STEP as usize) {
        for x in (STEP / 2..s.seen.w).step_by(STEP as usize) {
            n += 1;
            let (way, d) = (s.seen.ray(x, y), s.seen.dist(x, y, s.ahead));
            let Some(hit) = g.space.ray(s.seen.cam, way, d.min(80.0) + 0.05, |b| b.soft) else { continue };
            let b = &g.space.bodies[hit.body.unwrap_or(0)];
            let [p, q, r] = b.tri(hit.tri);
            // Gespiegelte Dinge drehen den Umlauf um
            let front = (q - p).cross(r - p).dot(way) * b.m.determinant().signum() < 0.0;
            let part = &b.shape.materials[b.shape.mat[hit.tri as usize] as usize];
            let open = mats.iter().find(|m| m.0 == *part).is_some_and(|m| m.1.two_sided || m.1.cutout || m.1.cloth);
            if front || open {
                continue;
            }
            let e = hits.entry(b.id).or_insert((0, [x, y, x, y]));
            let r = e.1;
            *e = (e.0 + 1, [r[0].min(x), r[1].min(y), r[2].max(x), r[3].max(y)]);
        }
    }
    let row = |(id, (k, rect)): (u32, (u32, [u32; 4]))| {
        let (e, b) = (g.w.get(id)?, &g.space.bodies[g.space.body(id)?]);
        let share = k as f32 / n as f32;
        if share < LEAST {
            return None;
        }
        let f = if share > 0.02 && b.holds(s.seen.cam) {
            Finding::new("stuck", e, share, LEAST, "the camera is inside it".into())
                .fix("move the camera out, or keep it out with a collider".into())
        } else {
            let text = format!("{:.1} % of the picture shows the inside of the model", share * 100.0);
            Finding::new("hole", e, share, LEAST, text)
                .fix("close the model, turn its faces around, or set two_sided = true on the material".into())
        };
        Some(f.seen(rect))
    };
    hits.into_iter().filter_map(row).collect()
}
