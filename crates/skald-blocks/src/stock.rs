use crate::{
    cell::Cell,
    desc::{BlockDesc, BlocksDesc, ShapeDesc},
};
use std::collections::BTreeMap;

pub use crate::desc::ShapeDesc as Shape;

#[derive(Clone, Debug)]
pub struct Kind {
    pub name: String,
    pub desc: BlockDesc,
    pub shape: Shape,
    pub faces: [u16; 3],
    pub solid: bool,
    pub hides: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Stock {
    pub kinds: Vec<Kind>,
    pub materials: Vec<String>,
    by: BTreeMap<String, u16>,
}
impl Stock {
    pub fn new(d: &BlocksDesc) -> Self {
        let mut s = Self::default();
        let air = BlockDesc { solid: Some(false), clear: true, drop: "none".into(), ..Default::default() };
        s.kinds.push(Kind {
            name: "air".into(),
            desc: air,
            shape: ShapeDesc::Cube,
            faces: [0; 3],
            solid: false,
            hides: false,
        });
        for (n, b) in &d.block {
            s.by.insert(n.clone(), s.kinds.len() as u16);
            let side = if b.material.is_empty() { n.clone() } else { b.material.clone() };
            let or = |m: &String| if m.is_empty() { side.clone() } else { m.clone() };
            let faces = [side.clone(), or(&b.top), or(&b.bottom)].map(|m| s.material(m));
            let full = b.shape == ShapeDesc::Cube;
            s.kinds.push(Kind {
                name: n.clone(),
                shape: b.shape,
                faces,
                solid: b.solid.unwrap_or(full || b.shape == ShapeDesc::Slab),
                hides: full && !b.clear,
                desc: b.clone(),
            });
        }
        s
    }
    fn material(&mut self, name: String) -> u16 {
        let at = self.materials.iter().position(|m| *m == name).unwrap_or_else(|| {
            self.materials.push(name);
            self.materials.len() - 1
        });
        at as u16
    }
    pub fn cell(&self, name: &str) -> Option<Cell> {
        if name == "air" { Some(Cell(0)) } else { self.by.get(name).map(|k| Cell::new(*k, 0)) }
    }
    pub(crate) fn or_air(&self, name: &str) -> Cell {
        self.cell(name).unwrap_or_default()
    }
    pub fn kind(&self, c: Cell) -> &Kind {
        self.kinds.get(c.kind() as usize).unwrap_or(&self.kinds[0])
    }
    pub fn name(&self, c: Cell) -> &str {
        &self.kind(c).name
    }
    pub fn is_solid(&self, c: Cell) -> bool {
        self.kind(c).solid
    }
    pub fn is_liquid(&self, c: Cell) -> bool {
        self.kind(c).shape == ShapeDesc::Liquid
    }
    pub fn names(&self) -> Vec<&str> {
        self.by.keys().map(String::as_str).collect()
    }
}
