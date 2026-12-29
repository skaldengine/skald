use crate::{
    audio::book::Surfaces as Heard,
    land::Country,
    world::{Entity, World},
};
use glam::Vec2;
use skald_drive::Surfaces;
use skald_land::Dug;
use std::{collections::HashMap, sync::Arc};

const CELL: f32 = 0.5;
const MOST: usize = 8192;
const DEEP: f32 = 0.02;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bed {
    pub surface: u8,
    pub grip: f32,
    pub soft: f32,
    pub even: bool,
}
#[derive(Default)]
pub struct Beds {
    known: HashMap<(i32, i32), Bed>,
    of: usize,
    dug: Option<Arc<Dug>>,
}
#[derive(Clone, Copy)]
pub struct Names<'a> {
    pub all: &'a Surfaces,
    pub heard: &'a Heard,
    pub soil: u8,
}
impl Beds {
    pub fn at(&mut self, c: &Country, dug: Option<&Arc<Dug>>, n: &Names, p: Vec2) -> Bed {
        let of = std::ptr::from_ref(c) as usize;
        let same = self.of == of && self.dug.as_ref().map(Arc::as_ptr) == dug.map(Arc::as_ptr);
        if !same || self.known.len() >= MOST {
            self.known.clear();
            (self.of, self.dug) = (of, dug.cloned());
        }
        let key = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
        let mid = Vec2::new(key.0 as f32 + 0.5, key.1 as f32 + 0.5) * CELL;
        *self.known.entry(key).or_insert_with(|| look(c, dug.map(|d| &**d), n, mid))
    }
}
fn look(c: &Country, dug: Option<&Dug>, n: &Names, p: Vec2) -> Bed {
    for l in c.land.beside(p, 0.0).rev().filter(|l| !l.desc.surface.is_empty()) {
        let Some(near) = l.way.within(p, l.widest * 0.5) else { continue };
        let half = l.way.at(near.s).width * 0.5;
        if near.away <= half {
            let surface = by_name(n.all, n.heard, &[&l.desc.surface]).unwrap_or(0);
            return Bed { surface, grip: 1.0, soft: 0.0, even: near.away < half - 0.6 };
        }
    }
    let Some(i) = c.land.ground_on(p, dug) else {
        return Bed { surface: n.soil, grip: 1.0, soft: 0.0, even: false };
    };
    let g = &c.land.desc.ground[i];
    let set = g.material.get("set").and_then(|s| s.as_str()).unwrap_or_default();
    let surface = by_name(n.all, n.heard, &[&g.name, set]).unwrap_or(n.soil);
    let surface = if n.all.name(surface) == "wood" { n.all.find("dirt").unwrap_or(surface) } else { surface };
    Bed { surface, grip: g.grip, soft: g.soft, even: false }
}
pub fn by_name(all: &Surfaces, heard: &Heard, names: &[&str]) -> Option<u8> {
    let word = |n: &&str| all.find(n).or_else(|| n.split(|c: char| !c.is_ascii_alphabetic()).find_map(|w| all.find(w)));
    names.iter().find_map(word).or_else(|| {
        let k = heard.find(names.iter().copied())?;
        all.find(for_cars(&heard.get(k).name))
    })
}
pub fn of_thing(w: &World, all: &Surfaces, e: &Entity) -> Option<u8> {
    let painted = |m: &String| e.paint.as_ref().and_then(|p| p.get(m)).unwrap_or(m).clone();
    let mats: Vec<String> = w.materials_of(&e.model).iter().map(painted).collect();
    let names: Vec<&str> = mats.iter().map(|m| m.as_str()).collect();
    let heard = &w.book.surfaces;
    by_name(all, heard, &names).or_else(|| all.find(for_cars(&heard.get(w.surface_of(heard, e)?).name)))
}
pub fn for_cars(n: &str) -> &str {
    match n {
        "stone" | "tile" | "brick" => "concrete",
        "mud" | "earth" => "dirt",
        "leaves" | "moss" => "grass",
        n => n,
    }
}
pub fn snow(w: &World) -> [f32; 2] {
    let fallen = (w.weather.snow_depth / DEEP).clamp(0.0, 1.0);
    let painted = w.scene.weather.is_none() && w.scene.env.snow_cover > 0.3;
    [fallen, if painted { 1.0 } else { fallen }]
}
