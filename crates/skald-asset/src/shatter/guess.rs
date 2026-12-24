//! Wie ein gewöhnliches Modell brechen könnte, für das noch niemand etwas aufgeschrieben hat: aus den Namen seiner
//! Materialien, seiner Größe und seinen losen Teilen.
use super::{BreakDesc, PartDesc, Stuff};
use crate::{RawMesh, mesh::loose_parts};
use glam::Vec3;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Teile von Wörtern, an denen man einen Stoff erkennt. Der erste Treffer gilt: „Dachziegel“ sind Ton, kein Stein
const NAMES: [(Stuff, &[&str]); 5] = [
    (Stuff::Glass, &["glass", "window", "glas", "fenster", "crystal"]),
    (
        Stuff::Clay,
        &["clay", "adobe", "ceramic", "terracotta", "tile", "shingle", "pottery", "porcelain", "ziegel", "lehm"],
    ),
    (
        Stuff::Wood,
        &["wood", "oak", "pine", "beam", "plank", "timber", "board", "log", "bark", "door", "holz", "balken", "brett"],
    ),
    (Stuff::Metal, &["metal", "iron", "steel", "copper", "brass", "bronze", "gold", "silver", "eisen", "nail"]),
    (Stuff::Stone, &["stone", "brick", "rock", "concrete", "marble", "plaster", "mortar", "wall", "stein", "mauer"]),
];
/// Ab dieser Größe ist es ein Bauwerk, m
const TALL: f32 = 2.5;

/// Was sich über ein Modell sagen lässt, bevor es zum ersten Mal bricht
#[derive(Clone, Debug)]
pub struct Guess {
    pub desc: BreakDesc,
    pub size: Vec3,
    /// Lose Teile des Netzes, und wie viele davon Löcher haben
    pub parts: usize,
    pub open: usize,
    /// Materialien: Name, m² und der Stoff, den ihr Name verrät
    pub materials: Vec<(String, f32, Option<Stuff>)>,
}

impl Stuff {
    /// Der Stoff, nach dem ein Material klingt
    pub fn named(material: &str) -> Option<Self> {
        let m = material.to_lowercase();
        NAMES.iter().find(|(_, words)| words.iter().any(|w| m.contains(w))).map(|n| n.0)
    }
}
impl RawMesh {
    pub fn guess(&self) -> Guess {
        let at = |i: &u32| Vec3::from(self.vertices[*i as usize].pos);
        let (low, high) = self.indices.iter().map(at).fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        let size = (high - low).max(Vec3::ZERO);
        let mut area = vec![0.0f32; self.materials.len()];
        for (t, m) in self.indices.chunks_exact(3).zip(&self.tri_material) {
            let [a, b, c] = [&t[0], &t[1], &t[2]].map(at);
            area[*m as usize] += (b - a).cross(c - a).length() * 0.5;
        }
        let seen = self.materials.iter().zip(&area).filter(|m| *m.1 > 0.0);
        let materials: Vec<_> = seen.map(|(n, a)| (n.clone(), *a, Stuff::named(n))).collect();
        // Woraus das meiste ist, gilt für alles, was keinen sprechenden Namen hat
        let mut by_kind: BTreeMap<Stuff, f32> = BTreeMap::new();
        for (_, a, k) in &materials {
            k.iter().for_each(|k| *by_kind.entry(*k).or_default() += a);
        }
        let most = by_kind.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|k| *k.0);
        let part = loose_parts(&self.indices, &self.vertices);
        let parts = part.iter().max().map_or(0, |m| m + 1);
        let open = self.open_parts(&part);
        let long = size.max_element();
        let by_size = if long > TALL { 160 } else { 60 };
        let pieces = match parts {
            0..8 if long <= 1.0 => 24,
            0..8 => by_size,
            _ => (parts * 3 / 2).clamp(60, 400),
        };
        let usual: BreakDesc = serde_json::from_str("{}").expect("every key has a default");
        let (kind, building) = (most.unwrap_or_default(), long > TALL);
        let mut desc = BreakDesc { kind, pieces, parts: parts > 1, building, ..usual };
        if desc.parts {
            let other = materials.iter().filter_map(|(n, _, k)| Some((n, (*k)?))).filter(|m| m.1 != desc.kind);
            desc.of = other.map(|(n, k)| (n.clone(), PartDesc { kind: Some(k), ..Default::default() })).collect();
        }
        Guess { desc, size, parts, open, materials }
    }
    /// Teile, an deren Oberfläche etwas fehlt: Dort hat jede Kante nur auf einer Seite ein Dreieck
    fn open_parts(&self, part: &[usize]) -> usize {
        let key = |i: u32| self.vertices[i as usize].pos.map(|x| (x as f64 * 2e4).round() as i64);
        let mut edges: HashMap<([i64; 3], [i64; 3]), (i32, usize)> = HashMap::new();
        for (t, part) in self.indices.chunks_exact(3).zip(part) {
            let t = [key(t[0]), key(t[1]), key(t[2])];
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                match a.cmp(&b) {
                    std::cmp::Ordering::Less => edges.entry((a, b)).or_insert((0, *part)).0 += 1,
                    std::cmp::Ordering::Greater => edges.entry((b, a)).or_insert((0, *part)).0 -= 1,
                    std::cmp::Ordering::Equal => (),
                }
            }
        }
        edges.values().filter(|e| e.0 != 0).map(|e| e.1).collect::<BTreeSet<_>>().len()
    }
}

impl BreakDesc {
    /// Der Eintrag für `breakables.toml`, nur mit dem, was nicht ohnehin gilt
    pub fn to_toml(&self, name: &str) -> anyhow::Result<String> {
        let key = |n: &str| match n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') && !n.is_empty()
        {
            true => n.to_string(),
            false => format!("{n:?}"),
        };
        let word = |s: &Stuff| serde_json::to_string(s);
        let mut out = format!("[{}]\nkind = {}\npieces = {}\n", key(name), word(&self.kind)?, self.pieces);
        for (on, line) in [(self.parts, "parts = true\n"), (self.building, "building = true\n")] {
            out += if on { line } else { "" };
        }
        for (m, p) in &self.of {
            out += &format!("[{}.of.{}]\nkind = {}\n", key(name), key(m), word(&p.kind.unwrap_or(self.kind))?);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Vertex, pack_normal};

    /// Würfel mit halber Kante 0,5 an diesen Orten, jeder aus einem eigenen Material. `lid`: mit Deckel
    fn cubes(all: &[(&str, Vec3)], lid: bool) -> RawMesh {
        let mut m = RawMesh { materials: all.iter().map(|a| a.0.to_string()).collect(), ..Default::default() };
        for (k, (_, at)) in all.iter().enumerate() {
            for f in 0..if lid { 6 } else { 5 } {
                let (a, s) = (f / 2, if f % 2 == 0 { 0.5 } else { -0.5 });
                let (n, u, v) = (Vec3::AXES[a] * s, Vec3::AXES[(a + 1) % 3] * 0.5, Vec3::AXES[(a + 2) % 3] * s);
                let i = m.vertices.len() as u32;
                for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let pos = (*at + n + u * x + v * y).into();
                    m.vertices.push(Vertex { pos, normal: pack_normal(n * 2.0), ..Default::default() });
                }
                m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
                m.tri_material.extend([k as u32; 2]);
            }
        }
        m
    }
    #[test]
    fn a_model_tells_by_its_names_and_size_how_it_breaks() {
        let house = [("Old_Brick", Vec3::ZERO), ("brick2", Vec3::Y * 1.001), ("oakBeam", Vec3::Y * 2.002)];
        let g = cubes(&house, true).guess();
        assert_eq!((g.parts, g.open, g.desc.kind, g.desc.building), (3, 0, Stuff::Stone, true));
        assert_eq!(g.desc.of.keys().collect::<Vec<_>>(), ["oakBeam"]);
        let text = g.desc.to_toml("my house").unwrap();
        assert!(
            text.starts_with("[\"my house\"]\nkind = \"stone\"\n") && text.ends_with("of.oakBeam]\nkind = \"wood\"\n")
        );
        assert!(cubes(&house, true).shatter(&g.desc).is_ok());
        let g = cubes(&[("Material.001", Vec3::ZERO)], false).guess();
        assert_eq!((g.parts, g.open, g.desc.building, g.materials[0].2), (1, 1, false, None));
    }
}
