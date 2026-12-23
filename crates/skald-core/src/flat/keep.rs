//! Den Stand einer 2D-Szene festhalten und zurückholen, ohne ihre Dinge: die hält `world/keep.rs`. Karten und alles
//! Feste teilen sich ihre großen Listen mit dem Original, solange kein Skript eine Kachel ändert.
use super::{Eye2, Plane, Stage};
use skald_scene::flat2d::{AirDesc, CanvasDesc, KeptSpace, LayerDesc, Pool};

pub struct Kept {
    canvas: CanvasDesc,
    layers: Vec<LayerDesc>,
    airs: Vec<AirDesc>,
    eye: Eye2,
    others: Vec<Eye2>,
    stage: Stage,
    space: KeptSpace,
    pools: Vec<Pool>,
}
impl Plane {
    pub fn keep(&self) -> Kept {
        Kept {
            canvas: self.desc.canvas.clone(),
            layers: self.desc.layers.clone(),
            airs: self.desc.airs.clone(),
            eye: self.eye.clone(),
            others: self.others.clone(),
            stage: self.stage.clone(),
            space: self.space.keep(),
            pools: self.pools.clone(),
        }
    }
    pub fn go_back(&mut self, k: &Kept) {
        self.desc.canvas = k.canvas.clone();
        self.desc.layers = k.layers.clone();
        self.desc.airs = k.airs.clone();
        (self.eye, self.stage, self.pools) = (k.eye.clone(), k.stage.clone(), k.pools.clone());
        // Wie viele Bilder es gibt, gehört nicht zum Stand des Spiels
        self.others.iter_mut().zip(&k.others).for_each(|(o, k)| o.clone_from(k));
        self.space.go_back(&k.space);
    }
}
