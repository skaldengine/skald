//! Texturen auf dem, was man sieht: zu grob für diese Nähe, viel gröber als ringsum, sichtbar wiederholt.
use super::{Finding, Ground};
use crate::see::scan::Scan;
use glam::{Vec2, Vec3};
use skald_core::world::Entity;
use skald_render::MaterialDesc;
use std::collections::BTreeMap;

/// Eine Stelle im Bild mit ihrer Textur
struct Spot {
    /// Ort in Kacheln der Textur
    at: Vec2,
    /// Texturpunkte je Meter und Bildpunkte je Meter
    fine: f32,
    need: f32,
    /// Helligkeit der Farbe ohne Licht, 0 bis 100
    light: f32,
    px: [u32; 2],
}
/// Material eines Dings und alle Stellen davon
type Spots = BTreeMap<(u32, usize), (bool, Vec<Spot>)>;

/// `size`: Kantenlänge eines Textursatzes in Punkten
pub fn surface(
    g: &Ground,
    s: &Scan,
    mats: &[(String, MaterialDesc)],
    mut size: impl FnMut(&str) -> u32,
) -> Vec<Finding> {
    let all = collect(g, s, mats, &mut size);
    let seen = s.seen.w * s.seen.h / (STEP * STEP);
    let mut out = vec![];
    // Was im Bild üblich ist: Median über alle Dinge. Das Gelände ist immer gröber.
    let thing = |id: u32| g.space.body(id).is_some_and(|i| !g.space.bodies[i].land());
    let near = all.iter().filter(|(k, _)| thing(k.0));
    let mut common: Vec<f32> = near.flat_map(|v| &v.1.1).map(|p| p.fine).collect();
    common.sort_by(f32::total_cmp);
    let common = common.get(common.len() / 2).copied().unwrap_or(1.0);
    for ((id, mat), (detail, spots)) in &all {
        let Some(e) = g.w.get(*id) else { continue };
        if (spots.len() as f32) < seen as f32 * 0.004 {
            continue;
        }
        let name = &mats[*mat].0;
        let more = blurry(e, name, *detail, spots).or_else(|| density(e, name, spots, common).filter(|_| thing(*id)));
        out.extend(more.into_iter().chain(repeats(e, name, spots)).map(|f| f.seen(rect(spots))));
    }
    out
}
/// Jeder wievielte Bildpunkt je Richtung
const STEP: u32 = 4;

fn collect(g: &Ground, s: &Scan, mats: &[(String, MaterialDesc)], size: &mut impl FnMut(&str) -> u32) -> Spots {
    let mut out = Spots::new();
    // Bildpunkte je Meter in einem Meter Entfernung
    let sharp = s.seen.ray(s.seen.w / 2, 0).angle_between(s.seen.ray(s.seen.w / 2, s.seen.h - 1));
    let sharp = s.img.h as f32 / (2.0 * (sharp * 0.5).tan());
    for y in (STEP / 2..s.seen.h).step_by(STEP as usize) {
        for x in (STEP / 2..s.seen.w).step_by(STEP as usize) {
            let id = s.owner_at(x, y);
            let Some(b) = g.space.body(id).map(|i| &g.space.bodies[i]) else { continue };
            let (d, way) = (s.seen.dist(x, y, s.ahead), s.seen.ray(x, y));
            // Dieselbe Fläche auf der CPU: Sie verrät Material und Lage in der Textur
            let slack = 0.05 + b.shape.error * b.scale * 3.0;
            let Some((_, tri)) = b.ray(s.seen.cam, way, d + slack).filter(|h| (h.0 - d).abs() < slack) else {
                continue;
            };
            let Some(e) = g.w.get(id) else { continue };
            let part = &b.shape.materials[b.shape.mat[tri as usize] as usize];
            let part = e.paint.as_ref().and_then(|p| p.get(part)).unwrap_or(part);
            let Some(k) = mats.iter().position(|m| m.0 == *part) else { continue };
            let m = &mats[k].1;
            if !m.special.is_empty() || m.bare() || m.a.set.is_empty() || m.cutout || m.emissive != [0.0; 3] {
                continue;
            }
            let ([p0, p1, p2], [u0, u1, u2]) = (b.tri(tri), b.shape.uv[tri as usize]);
            let hit = s.seen.cam + way * d;
            let n = (p1 - p0).cross(p2 - p0);
            let tile = 1.0 / m.a.size.max(1e-3);
            let (at, per_m) = if m.a.uv {
                let part = |a: Vec3, b: Vec3| (a - hit).cross(b - hit).dot(n) / n.length_squared();
                let (a, b, c) = (part(p1, p2), part(p2, p0), part(p0, p1));
                let area = n.length().max(1e-9);
                ((u0 * a + u1 * b + u2 * c) * tile, ((u1 - u0).perp_dot(u2 - u0).abs() / area).sqrt() * tile)
            } else {
                let q = e.rot.inverse() * (hit - e.pos);
                let n = (e.rot.inverse() * n).abs();
                let flat = if n.x > n.y && n.x > n.z {
                    Vec2::new(q.z, -q.y)
                } else if n.y > n.z {
                    Vec2::new(q.x, q.z)
                } else {
                    Vec2::new(q.x, -q.y)
                };
                (flat * tile, tile)
            };
            let [r, gr, bl] = s.seen.albedo[(y * s.seen.w + x) as usize];
            let light = 100.0 * (0.21 * r + 0.72 * gr + 0.07 * bl).max(0.0).cbrt();
            out.entry((id, k)).or_insert_with(|| (!m.a.uv && m.a.detail > 0.0, vec![])).1.push(Spot {
                at,
                fine: per_m * size(&m.a.set) as f32,
                need: sharp / d,
                light,
                px: [x, y],
            });
        }
    }
    out
}
fn rect(spots: &[Spot]) -> [u32; 4] {
    spots.iter().fold([u32::MAX, u32::MAX, 0, 0], |r, s| {
        [r[0].min(s.px[0]), r[1].min(s.px[1]), r[2].max(s.px[0]), r[3].max(s.px[1])]
    })
}
fn median(v: impl Iterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = v.collect();
    v.sort_by(f32::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}
/// Bildpunkte je Texturpunkt. `detail`: Das Material legt aus der Nähe eine feinere Struktur darüber
fn blurry(e: &Entity, mat: &str, detail: bool, spots: &[Spot]) -> Option<Finding> {
    let most = if detail { 12.0 } else { 4.0 };
    let v = median(spots.iter().map(|s| s.need / s.fine.max(1e-6)));
    (v > most).then(|| {
        Finding::new("blurry", e, v, most, format!("one texel of material {mat} covers {v:.1} pixels"))
            .fix("give the material a smaller 'size', a larger texture, or 'detail' (without uv)".into())
    })
}
fn density(e: &Entity, mat: &str, spots: &[Spot], common: f32) -> Option<Finding> {
    const MOST: f32 = 8.0;
    let (fine, need) = (median(spots.iter().map(|s| s.fine)), median(spots.iter().map(|s| s.need)));
    let (k, word) = if fine < common { (common / fine.max(1e-6), "coarser") } else { (fine / common, "finer") };
    // Feiner als ein Bildpunkt sieht niemand den Unterschied
    (k > MOST && fine.min(common) < need).then(|| {
        let text =
            format!("material {mat} has {fine:.0} texels per metre, {k:.0} times {word} than usual in this picture");
        Finding::new("density", e, k, MOST, text).fix("change 'size' of the material".into())
    })
}
/// Unterschied der Felder einer Kachel, der ins Auge fällt, in Stufen der Helligkeit
const PATTERN: f32 = 2.2;

fn repeats(e: &Entity, mat: &str, spots: &[Spot]) -> Option<Finding> {
    let (same, tiles) = pattern(spots)?;
    let text = format!("{tiles} tiles of material {mat} show the same pattern");
    let fix = "break it up: 'detail' (without uv), a second layer 'b', 'wear', 'moss', or a larger 'size'".into();
    Some(Finding::new("repeats", e, same, PATTERN, text).fix(fix))
}
/// Dieselben hellen und dunklen Flecken in jeder Kachel: Mittel über alle Kacheln, je Feld einer Kachel.
/// Rückgabe: wie stark und in wie vielen Kacheln
fn pattern(spots: &[Spot]) -> Option<(f32, usize)> {
    /// Felder je Kante einer Kachel. Feiner sieht das Auge aus der Ferne kein Muster
    const N: usize = 6;
    const TILES: usize = 12;
    let mut fields = vec![BTreeMap::<(i32, i32), (f32, u32)>::new(); N * N];
    let mut tiles = std::collections::BTreeSet::new();
    let mean = spots.iter().map(|s| s.light).sum::<f32>() / spots.len() as f32;
    for s in spots {
        let (t, f) = (s.at.floor(), s.at - s.at.floor());
        let k = (f.y * N as f32) as usize % N * N + (f.x * N as f32) as usize % N;
        let key = (t.x as i32, t.y as i32);
        tiles.insert(key);
        let c = fields[k].entry(key).or_insert((0.0, 0));
        *c = (c.0 + s.light - mean, c.1 + 1);
    }
    if tiles.len() < TILES {
        return None;
    }
    // Je Feld: Wert jeder Kachel, dann Mittel und Streuung zwischen den Kacheln
    let (mut same, mut each, mut n) = (0.0f32, 0.0f32, 0.0f32);
    for f in fields.iter().filter(|f| f.len() >= 4) {
        let v: Vec<f32> = f.values().map(|c| c.0 / c.1 as f32).collect();
        let m = v.iter().sum::<f32>() / v.len() as f32;
        let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f32>() / v.len() as f32;
        // Der Zufall trägt zum Mittel bei, je mehr Kacheln, desto weniger
        (same, each, n) = (same + (m * m - var / v.len() as f32).max(0.0), each + var, n + 1.0);
    }
    if n < (N * N) as f32 * 0.6 {
        return None;
    }
    let (same, each) = ((same / n).sqrt(), (each / n).sqrt());
    (same > PATTERN && same > each * 0.5).then_some((same, tiles.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn spots(f: impl Fn(f32, f32) -> f32) -> Vec<Spot> {
        let at = |i: u32| Vec2::new((i % 120) as f32 * 0.071, (i / 120) as f32 * 0.053);
        (0..120 * 90)
            .map(|i| (at(i), i))
            .map(|(a, i)| Spot { at: a, fine: 1.0, need: 1.0, light: f(a.x, a.y), px: [i % 120, i / 120] })
            .collect()
    }
    #[test]
    fn only_a_pattern_in_every_tile_counts() {
        let tiled = spots(|x, y| 50.0 + 8.0 * (x * std::f32::consts::TAU).sin() * (y * std::f32::consts::TAU).cos());
        assert_eq!(pattern(&tiled).unwrap().1, 45);
        let free = spots(|x, y| 50.0 + 8.0 * (x * 2.7).sin() * (y * 3.9).cos());
        assert!(pattern(&free).is_none());
    }
}
