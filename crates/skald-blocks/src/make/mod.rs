//! Aus der Beschreibung jedes Stück ausrechnen, gleich in welcher Reihenfolge und auf welchem Thread. Dasselbe Stück
//! ist immer dasselbe.
mod build;
mod cave;
mod ground;
mod keep;
mod ore;
mod sheet;
mod tree;

pub use ground::Column;
pub(crate) use sheet::Sheet;

use crate::{
    cell::{AIR, Cell, EDGE, Key, index, inside},
    desc::BlocksDesc,
    stock::Stock,
};
use build::Build;
use cave::Caves;
use glam::{IVec2, IVec3};
use keep::Keep;
use std::sync::Arc;

/// Ab dieser Stufe stehen keine Bäume und Häuser mehr einzeln da
const BARE: u8 = 3;

/// Was alles in einem Stück steht
#[derive(Clone, PartialEq, Debug)]
pub enum Body {
    /// Überall dasselbe: Himmel, tiefer Fels, Meer
    Same(Cell),
    /// Nach [`index`] geordnet
    Full(Vec<Cell>),
}
impl Body {
    pub fn get(&self, i: usize) -> Cell {
        match self {
            Self::Same(c) => *c,
            Self::Full(v) => v[i],
        }
    }
    pub fn set(&mut self, i: usize, c: Cell) {
        if let Self::Same(old) = self {
            if *old == c {
                return;
            }
            *self = Self::Full(vec![*old; crate::cell::CELLS]);
        }
        if let Self::Full(v) = self {
            v[i] = c;
        }
    }
    /// Steht überall dasselbe, genügt es einmal
    pub(crate) fn slim(self) -> Self {
        match self {
            Self::Full(v) if v.iter().all(|c| *c == v[0]) => Self::Same(v[0]),
            b => b,
        }
    }
}

/// Zellen aus den Namen einer Gegend
struct Soil {
    top: Cell,
    under: Cell,
    shore: Cell,
    far: Cell,
    plants: Vec<(Cell, f32, f32)>,
    /// Nummer des Baums und bis zu welchem Anteil er drankommt
    trees: Vec<(usize, f32)>,
}
pub struct Maker {
    pub desc: BlocksDesc,
    pub stock: Stock,
    soils: Vec<Soil>,
    rock: Cell,
    bed: Cell,
    water: Cell,
    ores: Vec<ore::Ore>,
    trees: Vec<tree::Tree>,
    builds: Vec<Build>,
    caves: Caves,
    seed: u32,
    keep: Keep,
}
impl Maker {
    pub fn new(desc: BlocksDesc) -> Self {
        let stock = Stock::new(&desc);
        let of = |n: &str| stock.or_air(n);
        let or = |n: &str, other: Cell| if n.is_empty() { other } else { stock.or_air(n) };
        let names: Vec<&String> = desc.tree.keys().collect();
        let soil = |b: &crate::desc::BiomeDesc| {
            let mut sum = 0.0;
            let mut seat = |s: &crate::desc::SeatDesc| {
                sum += s.percent * 0.01;
                (names.iter().position(|n| **n == s.kind).unwrap_or(0), sum)
            };
            let (top, under) = (of(&b.top), of(&b.under));
            Soil {
                top,
                under,
                shore: or(&b.shore, under),
                far: or(&b.far, top),
                plants: b.plant.iter().map(|p| (of(&p.block), p.percent * 0.01, p.patchy)).collect(),
                trees: b.tree.iter().map(&mut seat).collect(),
            }
        };
        let seed = (desc.seed ^ desc.seed >> 32) as u32;
        let rock = of(&desc.rock);
        Self {
            soils: desc.biome.iter().map(soil).collect(),
            rock,
            bed: or(&desc.bed, rock),
            water: of(&desc.water),
            ores: desc.ore.iter().map(|o| ore::Ore::new(o, &stock, rock)).collect(),
            trees: desc.tree.values().map(|t| tree::Tree::new(t, &stock)).collect(),
            builds: desc.build.iter().map(|b| Build::new(b, &desc, &stock)).collect(),
            caves: Caves::new(&desc.cave, seed),
            seed,
            keep: Keep::default(),
            stock,
            desc,
        }
    }
    /// So sieht dieses Stück aus, bevor jemand etwas daran ändert
    pub fn piece(&self, key: Key) -> Arc<Body> {
        self.keep.body(key, || self.make(key))
    }
    /// Über und unter der Welt
    pub fn outside(&self, key: Key) -> Option<Cell> {
        let (lo, top) = (key.lo().y, self.desc.height);
        // Unter der Welt gilt alles als Fels: Dort sieht niemand hin, und seine Seiten kosten sonst Dreiecke
        if lo < 0 { Some(self.bed) } else { (lo >= top).then_some(AIR) }
    }
    fn make(&self, key: Key) -> Body {
        if let Some(c) = self.outside(key) {
            return Body::Same(c);
        }
        let land = self.sheet(key.level, IVec2::new(key.x, key.z));
        let (lo, top) = (key.lo().y, key.lo().y + key.size());
        // Über allem, was hier wachsen und stehen kann, ist nur Luft
        let room = (tree::REACH.y + 2).max(self.builds.iter().map(Build::tall).max().unwrap_or(0));
        if lo >= self.desc.sea && lo > land.high + room {
            return Body::Same(AIR);
        }
        let mut g = Grid { key, lo: key.lo(), step: key.step(), cells: vec![AIR; crate::cell::CELLS] };
        self.lay(&mut g, &land);
        if key.level == 0 {
            if lo <= land.high {
                self.sprinkle(&mut g);
            }
            if top > land.low {
                self.plant(&mut g);
            }
            self.raise(&mut g);
            if top > land.low {
                self.strew(&mut g, &land);
            }
        } else if key.level < BARE {
            self.plant(&mut g);
            self.raise(&mut g);
        }
        Body::Full(g.cells).slim()
    }
    /// Boden an dieser Stelle, wie er entstand
    pub fn column(&self, x: i32, z: i32) -> Column {
        self.keep.column(IVec2::new(x, z), || self.survey(x as f64, z as f64))
    }
    /// Name der Gegend
    pub fn biome(&self, x: i32, z: i32) -> &str {
        &self.desc.biome[self.column(x, z).biome as usize].name
    }
    /// Was hier entstand
    pub fn cell(&self, p: IVec3) -> Cell {
        self.piece(Key::of(p)).get(index(inside(p)))
    }
    /// Ein trockener Platz im Freien nahe bei `p`, auf dem man stehen kann: der Block, in dem die Füße sind
    pub fn dry(&self, p: IVec2) -> IVec3 {
        for r in 0..64 {
            for k in 0..(r * 8).max(1) {
                let (side, along) = (k / (r * 2).max(1), k % (r * 2).max(1) - r);
                let o = [IVec2::new(along, -r), IVec2::new(r, along), IVec2::new(-along, r), IVec2::new(-r, -along)];
                let q = p + o[side.min(3) as usize] * 4;
                let c = self.column(q.x, q.y);
                let feet = IVec3::new(q.x, c.y + 1, q.y);
                let free = |y: i32| !self.stock.is_solid(self.cell(feet + IVec3::Y * y));
                if c.y >= self.desc.sea && !free(-1) && free(0) && free(1) {
                    return feet;
                }
            }
        }
        IVec3::new(p.x, self.desc.sea.max(self.column(p.x, p.y).y) + 1, p.y)
    }
}

/// Ein Stück, das gerade entsteht. Orte darin sind Blöcke der Welt, auch auf groben Stufen
pub(crate) struct Grid {
    pub key: Key,
    pub lo: IVec3,
    pub step: i32,
    pub cells: Vec<Cell>,
}
impl Grid {
    fn at(&self, p: IVec3) -> Option<usize> {
        let c = (p - self.lo).div_euclid(IVec3::splat(self.step));
        (c.min_element() >= 0 && c.max_element() < EDGE).then(|| index(c))
    }
    /// `None`: liegt nicht in diesem Stück
    pub fn get(&self, p: IVec3) -> Option<Cell> {
        self.at(p).map(|i| self.cells[i])
    }
    /// `over`: Darf es ersetzen, was da steht? Grobe Stufen füllen nur Luft, sonst fräße ein Fenster ein ganzes Haus
    pub fn put(&mut self, p: IVec3, c: Cell, over: impl Fn(Cell) -> bool) {
        let Some(i) = self.at(p) else { return };
        let free = if self.step == 1 { over(self.cells[i]) } else { self.cells[i].is_air() && !c.is_air() };
        if free {
            self.cells[i] = c;
        }
    }
    /// Reicht ein Quader in dieses Stück?
    pub fn meets(&self, lo: IVec3, hi: IVec3) -> bool {
        let end = self.lo + self.key.size() - 1;
        lo.cmple(end).all() && hi.cmpge(self.lo).all()
    }
}
