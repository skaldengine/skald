//! Wege durch die Luft: freie Würfel in Achterbäumen. Wo nichts ist, reicht ein großer Würfel, nur an Festem wird es
//! fein. So bleibt auch ein ganzes Tal klein.
mod path;
mod tree;

use glam::{IVec3, Vec3};
use std::sync::Arc;
pub use tree::Chunk;
use tree::LEVELS;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirDesc {
    /// Halbe Breite des Fliegenden
    pub radius: f32,
    /// Kante des kleinsten Würfels in Metern
    pub cell: f32,
    pub low: Vec3,
    pub high: Vec3,
}
impl AirDesc {
    /// Kante eines Stücks, das für sich gebaut wird
    pub fn chunk(&self) -> f32 {
        self.cell * (1 << LEVELS) as f32
    }
    pub fn count(&self) -> IVec3 {
        ((self.high - self.low) / self.chunk()).ceil().as_ivec3().max(IVec3::ONE)
    }
    /// Untere Ecke des Stücks mit dieser Nummer
    pub fn corner(&self, i: usize) -> Vec3 {
        let (n, i) = (self.count(), i as i32);
        let c = IVec3::new(i % n.x, i / n.x % n.y, i / (n.x * n.y));
        self.low + c.as_vec3() * self.chunk()
    }
    /// Ein Stück bauen. `hit(Mitte, halbe Kante)`: Berührt dieser Würfel etwas Festes?
    pub fn build(&self, i: usize, hit: &dyn Fn(Vec3, f32) -> bool) -> Chunk {
        let (c, s) = (self.corner(i), self.chunk());
        Chunk::new(&|low, size| hit(c + low + size * 0.5, size * 0.5 + self.radius), s)
    }
}
/// Eine Kopie teilt sich die Stücke mit ihm
#[derive(Clone)]
pub struct Air {
    pub desc: AirDesc,
    chunks: Vec<Option<Arc<Chunk>>>,
    pub version: u32,
}
/// Freier Würfel
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cube {
    id: u64,
    low: Vec3,
    size: f32,
}
impl Cube {
    fn mid(&self) -> Vec3 {
        self.low + self.size * 0.5
    }
}
impl Air {
    pub fn new(desc: AirDesc) -> Self {
        let n = desc.count();
        Self { desc, chunks: vec![None; (n.x * n.y * n.z) as usize], version: 0 }
    }
    /// Zahl der Stücke
    pub fn chunks(&self) -> usize {
        self.chunks.len()
    }
    pub fn set(&mut self, i: usize, c: Arc<Chunk>) {
        self.chunks[i] = Some(c);
        self.version += 1;
    }
    pub fn bytes(&self) -> usize {
        self.chunks.iter().flatten().map(|c| c.bytes()).sum()
    }
    /// Alle freien Würfel, die den Quader low–high berühren
    fn touch(&self, low: Vec3, high: Vec3, f: &mut dyn FnMut(Cube)) {
        let (n, s) = (self.desc.count(), self.desc.chunk());
        let a = ((low - self.desc.low) / s).floor().as_ivec3().max(IVec3::ZERO);
        let b = ((high - self.desc.low) / s).floor().as_ivec3().min(n - 1);
        for z in a.z..=b.z {
            for y in a.y..=b.y {
                for x in a.x..=b.x {
                    let i = ((z * n.y + y) * n.x + x) as usize;
                    let Some(c) = &self.chunks[i] else { continue };
                    let at = self.desc.low + IVec3::new(x, y, z).as_vec3() * s;
                    c.touch(low - at, high - at, s, &mut |node, l, size| {
                        f(Cube { id: (i as u64) << 32 | node as u64, low: at + l, size });
                    });
                }
            }
        }
    }
    fn cube(&self, p: Vec3) -> Option<Cube> {
        let mut out = None;
        self.touch(p, p, &mut |c| out = out.or(Some(c)));
        out
    }
    pub fn free(&self, p: Vec3) -> bool {
        self.cube(p).is_some()
    }
}
