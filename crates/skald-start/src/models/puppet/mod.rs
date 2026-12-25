mod cape;
mod limbs;
mod skeleton;

use skald_asset::RawMesh;
use skeleton::{Marks, Skeleton};

pub fn puppet() -> RawMesh {
    let k = Marks::new();
    let mut s = Skeleton::body(&k);
    cape::bones(&mut s);
    let mut m = RawMesh::default();
    limbs::body(&mut m, &s, &k, false);
    cape::collar(&mut m, &s);
    cape::sheet(&mut m, &s);
    m.bones = s.bones();
    m
}
pub fn footballer() -> RawMesh {
    let k = Marks::new();
    let s = Skeleton::body(&k);
    let mut m = RawMesh::default();
    limbs::body(&mut m, &s, &k, true);
    m.bones = s.bones();
    m
}
