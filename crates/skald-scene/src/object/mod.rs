mod block;
mod build;
mod component;
mod components;
mod describe;
mod engine;
mod fault;
mod field;
mod finish;
mod form;
mod idle;
mod known;
mod order;
mod path;
mod place;
mod read;
mod sheet;
mod tidy;
mod written;

pub use component::{CALLS, Component, Owner, Stated, Values};
pub use components::Components;
pub use engine::{look, own};
pub use fault::{At, Fault, closest};
pub use field::{Field, Range, Want};
pub use known::Known;
pub use path::{DEPTH, Path};
pub use place::Place;
pub use read::read;
pub use written::{changed, written};

pub(crate) use build::{full, prefab, scene, sheet};
pub(crate) use form::{Form, form};
pub(crate) use idle::idle;
use sheet::Sheet;

use glam::Vec3;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Debug)]
pub struct Object {
    pub path: Path,
    pub named: bool,
    pub parent: Option<usize>,
    pub prefab: Option<String>,
    pub pos: Vec3,
    pub rot: [f32; 3],
    pub scale: Vec3,
    pub socket: Option<String>,
    pub ground: bool,
    pub active: bool,
    pub visible: bool,
    pub save: bool,
    pub tags: Vec<String>,
    pub looks: Values,
    pub components: BTreeMap<String, Values>,
    pub at: At,
    pub by: At,
}
impl Object {
    pub fn place(&self) -> Place {
        Place { pos: self.pos, rot: crate::quat_deg(self.rot), scale: self.scale }
    }
    pub fn places(list: &[Self]) -> Vec<Place> {
        let mut all: Vec<Place> = Vec::with_capacity(list.len());
        for o in list {
            let own = o.place();
            all.push(o.parent.map_or(own, |p| all[p].below(own)));
        }
        all
    }
}
