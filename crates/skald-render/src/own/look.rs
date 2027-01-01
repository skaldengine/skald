use super::{
    Does, Grids, Shade, Shelf,
    parse::{CELL, DRAW, LIGHT, PARTICLE, RIBBON, SCREEN, SPECK, UI, WATER},
};
use crate::{View, res::Resources};
use anyhow::{Result, ensure};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OwnLook {
    pub shader: String,
    pub values: Shade,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hook {
    Particle,
    Ribbon,
    Cell,
    Speck,
    Screen,
    Draw,
    Light,
    Water,
    Ui,
}
impl Hook {
    fn wants(self) -> &'static str {
        match self {
            Self::Particle => PARTICLE,
            Self::Ribbon => RIBBON,
            Self::Cell => CELL,
            Self::Speck => SPECK,
            Self::Screen => SCREEN,
            Self::Draw => DRAW,
            Self::Light => LIGHT,
            Self::Water => WATER,
            Self::Ui => UI,
        }
    }
    pub fn has(self, d: Does) -> bool {
        match self {
            Self::Particle => d.particle,
            Self::Ribbon => d.ribbon,
            Self::Cell => d.cell,
            Self::Speck => d.speck,
            Self::Screen => d.screen,
            Self::Draw => d.draw,
            Self::Light => d.light,
            Self::Water => d.water,
            Self::Ui => d.ui,
        }
    }
}
impl Shelf {
    pub fn fits(&self, hook: Hook, shader: &str, values: &Shade) -> Result<()> {
        if shader.is_empty() {
            ensure!(values.is_empty(), "`values` belong to a shader of the game, add `shader = \"name\"`");
            return Ok(());
        }
        if self.is_broken(shader) {
            return Ok(());
        }
        let s = self.get(shader)?.1;
        ensure!(hook.has(s.does), "{} needs a function `{}` to be used here", s.label, hook.wants());
        values.iter().try_for_each(|(name, g)| s.fits(name, g))
    }
}
impl Resources {
    pub(super) fn own_looks<'a>(
        &self,
        all: impl ExactSizeIterator<Item = (Hook, &'a String, &'a Shade)>,
        grids: &Grids,
        out: &mut Vec<[f32; 4]>,
    ) -> u32 {
        let base = out.len();
        out.resize(base + all.len(), [0.0; 4]);
        for (k, (hook, shader, values)) in all.enumerate() {
            let Some((nr, s)) = self.own.shelf.find(shader).filter(|s| hook.has(s.1.does)) else { continue };
            let first = self.own_rows(nr, [Some(values), None, None], (grids, 0), out) as f32;
            out[base + k] = [nr as f32, first, first, s.does.particle as u8 as f32];
        }
        base as u32
    }
    pub(super) fn own_ui(&self, v: &View, grids: &Grids, out: &mut Vec<[f32; 4]>) -> u32 {
        self.own_looks(v.ui_looks.iter().map(|l| (Hook::Ui, &l.shader, &l.values)), grids, out)
    }
    pub(crate) fn only_ui(&self, v: &View) -> Vec<[f32; 4]> {
        let mut out = vec![];
        self.own_ui(v, &Grids::default(), &mut out);
        out
    }
    pub(super) fn own_waters(&self, v: &View, grids: &Grids, out: &mut Vec<[f32; 4]>) -> u32 {
        let all = &v.water.list;
        if all.iter().all(|w| w.shader.is_empty()) {
            return 0;
        }
        let base = out.len();
        out.resize(base + all.len(), [0.0; 4]);
        for (k, w) in all.iter().enumerate() {
            let Some((nr, _)) = self.own.shelf.find(&w.shader).filter(|s| Hook::Water.has(s.1.does)) else { continue };
            let given = [Some(&w.values), v.waters.get(&w.name), None];
            let first = self.own_rows(nr, given, (grids, 0), out) as f32;
            out[base + k] = [nr as f32, first, first, 0.0];
        }
        base as u32
    }
}
