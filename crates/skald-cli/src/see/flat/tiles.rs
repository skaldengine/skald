//! Fehler in Karten: Spalten, in denen eine Figur hängen bleibt, und Kacheln, zwischen denen man hindurchsieht.
use crate::see::find::Finding;
use glam::{Vec2, Vec3};
use skald_core::{flat::Placed, world::World};
use std::collections::BTreeMap;

pub fn tiles(w: &World) -> Vec<Finding> {
    let Some(p) = &w.flat else { return vec![] };
    let mut out: Vec<Finding> = p.stage.maps.iter().flat_map(seams).collect();
    if p.desc.canvas.gravity > 0.0 {
        out.extend(p.grounds().flat_map(|m| slits(w, m)));
    }
    out
}
fn at(p: Vec2) -> Vec3 {
    p.extend(0.0)
}
/// Eine einzelne fehlende Kachel im Boden: Meist fehlt da ein Zeichen in `rows`
fn slits(w: &World, p: &Placed) -> Vec<Finding> {
    let m = &p.map;
    if !m.grid.is_square() {
        return vec![];
    }
    let solid = |x: i32, y: i32| m.solid(x, y).is_some();
    let mut out = vec![];
    for y in 0..m.h as i32 {
        for x in 1..m.w as i32 - 1 {
            let beside = [x - 1, x + 1].iter().all(|x| solid(*x, y) && !solid(*x, y + 1));
            // Zwei Kacheln tief und genau eine breit
            if solid(x, y) || !beside || solid(x, y + 1) || solid(x, y - 1) || m.tile > 1.5 {
                continue;
            }
            let mid = m.middle(x, y);
            if w.flat
                .as_ref()
                .is_some_and(|f| f.grounds().any(|o| o.map.solid(o.map.find(mid).0, o.map.find(mid).1).is_some()))
            {
                continue;
            }
            let row = m.h as i32 - y;
            let text =
                format!("the ground of map '{}' misses one tile, row {row} from the top, sign {}", m.name, x + 1);
            let fix = "fill it, or make the gap at least two tiles wide so that it looks intended".into();
            out.push(Finding::whole("gap", m.tile, 0.0, text).at(at(mid)).fix(fix));
        }
    }
    out
}
/// Ringsum von ihresgleichen umgeben, und doch ist ihr Rand durchsichtig: eine Naht
fn seams(p: &Placed) -> Vec<Finding> {
    let (m, set) = (&p.map, &p.map.set);
    if !m.grid.is_square() {
        // Dort sind die Ecken der Bilder immer leer
        return vec![];
    }
    let mut found: BTreeMap<u16, (u32, Vec2)> = BTreeMap::new();
    let px = &set.atlas.color;
    for y in 0..m.h as i32 {
        for x in 0..m.w as i32 {
            let c = m.at(x, y);
            if c.tile == 0 || m.mask(x, y) != 255 {
                continue;
            }
            let [cx, cy, cw, ch] = set.atlas.cells[set.tiles[c.tile as usize - 1].cell(x, y, 255, 0.0) as usize];
            let clear = |x: u32, y: u32| px.px[(((cy + y) * px.w + cx + x) * 4 + 3) as usize] < 128;
            let edge =
                (0..cw).any(|i| clear(i, 0) || clear(i, ch - 1)) || (0..ch).any(|i| clear(0, i) || clear(cw - 1, i));
            let full = (0..ch).step_by(3).all(|j| (0..cw).step_by(3).all(|i| clear(i, j)));
            if edge && !full {
                found.entry(c.tile).or_insert((0, m.middle(x, y))).0 += 1;
            }
        }
    }
    let row = |(t, (n, p)): (u16, (u32, Vec2))| {
        let name = &set.tiles[t as usize - 1].name;
        let text =
            format!("tile '{name}' of tiles/{}.toml has holes at its edge where it is surrounded, {n} times", set.name);
        let fix = "make its middle picture opaque up to the edge, or give it 'fill'".into();
        Finding::whole("seam", n as f32, 0.0, text).at(at(p)).fix(fix)
    };
    found.into_iter().map(row).collect()
}
