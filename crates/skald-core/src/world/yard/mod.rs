mod blast;
mod cart;
mod hold;
mod impact;
mod join;
mod prefab;
mod rope;
mod sketch;
mod volume;

pub use blast::Blast;
pub use cart::Cart;
pub use impact::Impacts;
pub use join::end_in;
pub use volume::Volume;

use super::World;
use anyhow::{Context, Result};
use glam::Vec3;
use hold::Hold;
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct Yard {
    pub volumes: Vec<Volume>,
    pub carts: Vec<Cart>,
    pub(super) holds: Vec<Hold>,
    pub(super) impacts: Arc<Impacts>,
    pub(super) rang: Vec<f64>,
    pub sketch: bool,
}

#[derive(Clone, Debug)]
pub enum Stir {
    Touch { a: u32, b: u32, bodies: [u32; 2], kinds: [String; 2], pos: Vec3, normal: Vec3, speed: f32, impulse: f32 },
    Volume { name: String, who: u32, here: bool },
    Break { who: u32, pos: Vec3, area: f32, left: f32 },
    Collapse { who: u32, pos: Vec3, mass: f32, left: f32 },
    Crack { who: u32, pos: Vec3, area: f32 },
    Rip { who: u32, pos: Vec3 },
    Snap { name: String, id: u32, pos: Vec3 },
    Bump { who: u32, by: u32, pos: Vec3, dir: Vec3, speed: f32, impulse: f32 },
    Fall { who: u32 },
    Rest { who: u32 },
    Rise { who: u32 },
    Drop { who: u32, item: u32 },
}

fn called(kind: &str, name: &str, ends: &[&str]) -> String {
    if name.is_empty() { format!("{kind} {}", ends.join("-")) } else { format!("{kind} {name}") }
}
impl World {
    pub(super) fn furnish_yard(&mut self, zone: Option<usize>) -> Result<Vec<u32>> {
        let of = zone.map_or(&self.scene, |k| &self.zones[k].scene);
        let place = zone.map_or(&self.scene_name, |k| &self.zones[k].desc.scene).clone();
        let file = format!("scenes/{place}.toml");
        let (ropes, joints, volumes) = (of.rope.clone(), of.joint.clone(), of.volume.clone());
        let (cloths, of_carts) = (of.cloth.clone(), of.vehicle.clone());
        self.memory.lines.remove(&place);
        self.memory.spaces.remove(&place);
        let mut new = vec![];
        for d in &ropes {
            let from = self.phys.last_joint() + 1;
            let links = self.rope(d).with_context(|| format!("{file}, rope '{}'", d.name))?;
            new.extend(&links);
            self.know_line(&place, called("rope", &d.name, &[&d.a, &d.b]), from..self.phys.last_joint() + 1, links);
        }
        for d in &joints {
            let id = self.join(d).with_context(|| format!("{file}, joint '{}'", d.name))?;
            self.know_line(&place, called("joint", &d.name, &[&d.a, &d.b]), id..id + 1, vec![]);
        }
        for d in of_carts {
            let (name, key) = (d.name.clone(), called("vehicle", &d.name, &[&d.body]));
            self.vehicle(d).with_context(|| format!("{file}, vehicle '{name}'"))?;
            let wheels = self.yard.carts.last().map_or(vec![], |c| c.wheels.clone());
            new.extend(&wheels);
            self.know_line(&place, key, 0..0, wheels);
        }
        for (n, d) in volumes.into_iter().enumerate() {
            let id = self.volume(d)?;
            self.know_volume(&place, n, id);
            new.push(id);
        }
        for d in &cloths {
            new.push(self.hang(d).with_context(|| format!("{file}, cloth '{}'", d.name))?);
        }
        Ok(new)
    }
    pub fn pull_yard(&mut self) {
        self.draw_holds();
        self.carry_volumes();
        self.draw_volumes();
        self.drive_carts();
    }
    pub fn sound_yard(&mut self, t: &[crate::phys::Contact]) {
        self.place_wheels();
        self.ring(t);
        self.watch_volumes();
    }
}
