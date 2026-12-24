//! Bauwerke: kleine Pläne aus der Datei, verstreut über ihre Gegenden, jedes in eine der vier Richtungen gedreht.
use super::{Grid, Maker};
use crate::{
    cell::{AIR, Cell},
    desc::{BlocksDesc, BuildDesc, check},
    noise::Dice,
    stock::Stock,
};
use glam::{IVec2, IVec3};

/// So tief wird unter einem Haus am Hang aufgefüllt
const FOOT: i32 = 10;

pub struct Build {
    /// Breite, Schichten, Tiefe
    size: IVec3,
    /// `None`: lässt stehen, was da ist
    cells: Vec<Option<Cell>>,
    every: i32,
    biomes: Vec<bool>,
    sunk: i32,
    depth: Option<[i32; 2]>,
    foot: Cell,
}
impl Build {
    pub fn new(b: &BuildDesc, d: &BlocksDesc, stock: &Stock) -> Self {
        let layers: Vec<Vec<Vec<char>>> =
            b.layers.iter().map(|l| check::rows(l).map(|r| r.chars().collect()).collect()).collect();
        let deep = layers.iter().map(Vec::len).max().unwrap_or(0);
        let wide = layers.iter().flatten().map(Vec::len).max().unwrap_or(0);
        let size = IVec3::new(wide as i32, layers.len() as i32, deep as i32);
        let one = |x: usize, y: usize, z: usize| match layers[y].get(z).and_then(|r| r.get(x)) {
            None | Some('.') => None,
            Some(' ') => Some(AIR),
            Some(c) => b.key.get(&c.to_string()).map(|n| stock.or_air(n)),
        };
        let mut cells = vec![];
        for y in 0..layers.len() {
            for z in 0..deep {
                cells.extend((0..wide).map(|x| one(x, y, z)));
            }
        }
        Self {
            size,
            cells,
            every: b.every as i32,
            biomes: d.biome.iter().map(|x| b.biome.is_empty() || b.biome.contains(&x.name)).collect(),
            sunk: b.sunk,
            depth: b.depth,
            foot: stock.or_air(&b.foot),
        }
    }
    /// So viele Blöcke ragt es höchstens über den Boden
    pub fn tall(&self) -> i32 {
        if self.depth.is_some() { 0 } else { self.size.y - self.sunk }
    }
    fn get(&self, p: IVec3) -> Option<Cell> {
        self.cells[(p.x + p.z * self.size.x + p.y * self.size.x * self.size.z) as usize]
    }
    /// So liegt dieser Block, wenn das Ganze `turn` Vierteldrehungen macht
    fn turned(&self, p: IVec3, turn: i32) -> IVec3 {
        let (w, d) = (self.size.x - 1, self.size.z - 1);
        match turn {
            0 => p,
            1 => IVec3::new(d - p.z, p.y, p.x),
            2 => IVec3::new(w - p.x, p.y, d - p.z),
            _ => IVec3::new(p.z, p.y, w - p.x),
        }
    }
    fn set(&self, g: &mut Grid, at: IVec3, turn: i32, ground: impl Fn(i32, i32) -> i32) {
        for y in 0..self.size.y {
            for z in 0..self.size.z {
                for x in 0..self.size.x {
                    let p = IVec3::new(x, y, z);
                    let Some(c) = self.get(p) else { continue };
                    let q = at + self.turned(p, turn);
                    g.put(q, c, |_| true);
                    if y == 0 && !self.foot.is_air() && !c.is_air() {
                        let from = ground(q.x, q.z).max(q.y - FOOT);
                        (from..q.y).for_each(|y| g.put(q.with_y(y), self.foot, |c| c.is_air()));
                    }
                }
            }
        }
    }
}
impl Maker {
    /// Wo dieses Bauwerk in diesem Feld steht: untere Ecke und Drehung
    fn site(&self, k: usize, b: &Build, field: IVec2) -> Option<(IVec3, i32)> {
        let mut dice = Dice::new(IVec3::new(field.x, k as i32, field.y), self.seed ^ 0x91);
        let room = (b.every - check::BUILD as i32).max(1);
        let p = field * b.every + IVec2::new(dice.between(0, room), dice.between(0, room));
        let turn = dice.between(0, 3);
        let mid = p + IVec2::new(b.size.x, b.size.z) / 2;
        let c = self.column(mid.x, mid.y);
        if !b.biomes[c.biome as usize] {
            return None;
        }
        let y = match b.depth {
            Some([a, z]) => c.y - dice.between(a.min(z), a.max(z)) - b.size.y,
            // Nicht im Wasser
            None if c.y < self.desc.sea => return None,
            None => c.y + 1 - b.sunk,
        };
        (y > 0).then_some((IVec3::new(p.x, y, p.y), turn))
    }
    fn sites<'a>(&'a self, lo: IVec3, hi: IVec3) -> impl Iterator<Item = (&'a Build, IVec3, i32)> + 'a {
        let reach = check::BUILD as i32;
        self.builds.iter().enumerate().flat_map(move |(k, b)| {
            let of = |x: i32| x.div_euclid(b.every);
            let (xs, zs) = (of(lo.x - reach)..=of(hi.x), of(lo.z - reach)..=of(hi.z));
            zs.flat_map(move |z| xs.clone().map(move |x| IVec2::new(x, z)))
                .filter_map(move |f| self.site(k, b, f).map(|(at, turn)| (b, at, turn)))
        })
    }
    pub(super) fn raise(&self, g: &mut Grid) {
        let end = g.lo + g.key.size();
        let all: Vec<_> = self.sites(g.lo, end).collect();
        for (b, at, turn) in all {
            let far = IVec3::new(b.size.x.max(b.size.z), b.size.y, b.size.x.max(b.size.z));
            if g.meets(at - IVec3::Y * FOOT, at + far) {
                b.set(g, at, turn, |x, z| self.column(x, z).y);
            }
        }
    }
    /// Bauwerke, deren Mitte in diesem Umkreis liegt: Name, Mitte auf dem Boden
    pub fn builds_near(&self, at: IVec3, reach: i32) -> Vec<(&str, IVec3)> {
        let mut out: Vec<(&str, IVec3)> = self
            .sites(at - reach, at + reach)
            .map(|(b, p, _)| {
                let k = self.builds.iter().position(|x| std::ptr::eq(x, b)).unwrap_or(0);
                (&self.desc.build[k].name[..], p + IVec3::new(b.size.x / 2, 0, b.size.z / 2))
            })
            .filter(|(_, p)| (*p - at).with_y(0).abs().max_element() <= reach)
            .collect();
        out.sort_by_key(|(_, p)| ((*p - at).with_y(0).length_squared(), p.x, p.z));
        out
    }
}
