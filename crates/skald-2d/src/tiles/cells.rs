//! Was an Rauten und Sechsecken fest ist: jede Zelle für sich, mit dem Wissen, wo die nächste anschließt. So bleibt
//! an ihren Fugen niemand hängen.
use super::{Edge, Shape, TileMap, grid::GridKind};
use crate::solid::{Form, Solid};
use glam::Vec2;
use std::collections::HashMap;

fn all(m: &TileMap) -> impl Iterator<Item = (i32, i32)> + use<> {
    let (w, h) = (m.w as i32, m.h as i32);
    (0..h).flat_map(move |y| (0..w).map(move |x| (x, y)))
}
pub fn solids(m: &TileMap) -> Vec<Solid> {
    let (half, cut) = (m.grid.cell * 0.5, m.grid.cut());
    let mut out = vec![];
    for (x, y) in all(m) {
        let Some((_, one_way)) = m.solid(x, y) else { continue };
        let mid = m.middle(x, y);
        let firm = |by: Vec2| {
            let (x, y) = m.find(mid + by * 2.0);
            matches!(m.solid(x, y), Some((_, o)) if o == one_way)
        };
        // Mitten der acht möglichen Seiten, rechts beginnend gegen den Uhrzeiger. Manche sind nur eine Spitze
        let (a, b) = (half - cut, half - cut * 0.5);
        let sides = [(half.x, 0.0), (b.x, b.y), (0.0, half.y), (-b.x, b.y), (-half.x, 0.0), (-b.x, -b.y)];
        let sides = sides.into_iter().chain([(0.0, -half.y), (b.x, -b.y)]).map(|(x, y)| Vec2::new(x, y));
        let tip = |i: usize| i.is_multiple_of(4) && a.y < 1e-5 || i % 4 == 2 && a.x < 1e-5;
        let free: Vec<bool> = sides.enumerate().map(|(i, s)| tip(i) || !firm(s)).collect();
        let open = |i: usize| free[i] && (!tip(i) || free[(i + 1) % 8] && free[(i + 7) % 8]);
        let bits = (0..8).filter(|i| open(*i)).fold(0u8, |b, i| b | 1 << i);
        let form = Form::Cut(cut, if bits == 0 { 255 } else { bits });
        out.push(Solid { form, one_way, ..Solid::rect(mid - half, mid + half) });
    }
    out
}
pub fn edges(m: &TileMap) -> Vec<Edge> {
    let o = m.grid.outline();
    let mut out = vec![];
    for (x, y) in all(m).filter(|c| m.shade(c.0, c.1) != Shape::None) {
        let mid = m.middle(x, y);
        for i in 0..o.len() {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            let next = m.find(mid + a + b);
            if m.shade(next.0, next.1) == Shape::None {
                out.push([mid + a, mid + b]);
            }
        }
    }
    join(out)
}
/// Kanten, die gerade weitergehen, zu einer machen. Die kleine Zahl beim Runden hält glatte Maße von der Grenze fern
fn join(all: Vec<Edge>) -> Vec<Edge> {
    let key = |p: Vec2, d: Vec2| [p.x, p.y, d.x * 0.1, d.y * 0.1].map(|v| (v * 1000.0 + 0.137).round() as i64);
    let dir = |e: &Edge| (e[1] - e[0]).normalize_or_zero();
    let starts: HashMap<[i64; 4], usize> = all.iter().enumerate().map(|(i, e)| (key(e[0], dir(e)), i)).collect();
    let ends: HashMap<[i64; 4], usize> = all.iter().enumerate().map(|(i, e)| (key(e[1], dir(e)), i)).collect();
    let mut out = vec![];
    for e in all.iter().filter(|e| !ends.contains_key(&key(e[0], dir(e)))) {
        let (d, mut end) = (dir(e), e[1]);
        // Im Kreis geht es nie, denn die Richtung bleibt gleich
        while let Some(n) = starts.get(&key(end, d)) {
            end = all[*n][1];
        }
        out.push([e[0], end]);
    }
    out
}
pub fn triangles(m: &TileMap) -> Vec<Vec2> {
    let fan = |o: &[Vec2], out: &mut Vec<Vec2>| (1..o.len() - 1).for_each(|i| out.extend([o[0], o[i], o[i + 1]]));
    let dark = |x: i32, y: i32| m.shade(x, y) != Shape::None;
    let (o, mut out) = (m.grid.outline(), vec![]);
    for (x, y) in all(m).filter(|c| dark(c.0, c.1)) {
        let mid = m.middle(x, y);
        if m.grid.kind != GridKind::Iso {
            fan(&o.iter().map(|p| mid + *p).collect::<Vec<_>>(), &mut out);
        } else if x == 0 || !dark(x - 1, y) {
            // Rauten einer Reihe sind zusammen ein langes Viereck
            let last = (x..).take_while(|i| *i < m.w as i32 && dark(*i, y)).last().unwrap_or(x);
            let (end, half) = (m.middle(last, y), m.grid.cell * 0.5);
            let up = Vec2::new(0.0, half.y);
            let side = Vec2::new(half.x, 0.0);
            fan(&[mid - side, end - up, end + side, mid + up], &mut out);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Paper,
        solid::Solids,
        tiles::{MapDesc, SetDesc, TileSet},
    };
    use std::sync::Arc;
    fn map(head: &str, rows: &str) -> TileMap {
        let d: SetDesc = toml::from_str(&format!("{head}\n[tile.rock]\nkey = '#'\nsolid = true")).unwrap();
        let set = Arc::new(TileSet::build("a", &d, [Some(Paper::new(32, 32)), None, None]).unwrap());
        TileMap::parse(&MapDesc { rows: rows.into(), ..Default::default() }, set, 16.0).unwrap().0
    }
    const ISO: &str = "size = [32, 32]\ngrid = 'iso'\ncell = [32, 16]";
    #[test]
    fn a_wall_of_rhombs_has_four_long_edges() {
        let m = map(ISO, "...\n###\n...");
        let e = edges(&m);
        assert_eq!(e.len(), 4, "{e:?}");
        let long = e.iter().map(|e| e[0].distance(e[1])).fold(0.0, f32::max);
        assert!((long - 3.0 * 1.25f32.sqrt()).abs() < 1e-3, "{long}");
        assert_eq!(triangles(&m).len(), 6);
    }
    #[test]
    fn only_free_sides_push() {
        let s = solids(&map(ISO, "...\n###\n..."));
        let bits: Vec<u8> = s.iter().map(|s| if let Form::Cut(_, b) = s.form { b } else { 0 }).collect();
        // Der mittlere stößt nur nach rechts oben und links unten ab
        assert_eq!(bits[1], 1 << 1 | 1 << 5, "{bits:?}");
        assert_eq!(bits[0], 0b0011_1110, "{bits:?}");
        let mut all = Solids::default();
        s.iter().for_each(|s| all.add(*s));
        let m = map(ISO, "...\n###\n...").middle(1, 1);
        let (half, tiny) = (Vec2::splat(0.1), Vec2::new(0.9, 0.0));
        assert!(all.hit(m - half, m + half, 0).is_some());
        // Neben der Spitze ist im Rechteck der Zelle noch Platz
        let free = map(ISO, "#").middle(0, 0) + tiny + Vec2::Y * 0.4;
        let mut one = Solids::default();
        solids(&map(ISO, "#")).into_iter().for_each(|s| one.add(s));
        assert!(one.hit(free - half, free + half, 0).is_none());
    }
    #[test]
    fn a_hexagon_alone_is_six_edges() {
        let m = map("size = 16\ngrid = 'hex'", "...\n.#.\n...");
        assert_eq!((edges(&m).len(), triangles(&m).len()), (6, 12));
    }
}
