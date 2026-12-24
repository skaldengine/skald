//! Schritte des Spiels über das ganze Bild, `[[screen]]` in der Szene: auf allem Festen, vor dem Hochrechnen im Licht der
//! Szene, oder danach in fertigen Farben. Wer nicht zu sehen ist, steht nicht in der Liste und kostet nichts.
use super::Ctx;
use crate::{Instance, MAX_INST, ScreenAt};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Image, ImageDesc, Pipe, Pipelines};

/// Gegenstück: `Push` in shaders/own_screen_step.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    expo: u64,
    visible: u64,
    things: u64,
    image: u32,
    dest: u32,
    depth: u32,
    normals: u32,
    motion: u32,
    albedo: u32,
    material: u32,
    vis: u32,
    size: [u32; 2],
    row: u32,
    strength: f32,
    count: u32,
    pad: u32,
}
/// Was ein Schritt über ein Ding wissen kann: seine Nummer in der Welt, darüber die Marke, die das Spiel ihm gibt
fn known(i: &Instance) -> u32 {
    i.id & 0xff_ffff | (i.mark as u32) << 24
}
pub struct Screens {
    pipe: Option<Pipe>,
    /// Das Bild vor einem Schritt, für beide Stellen
    was: [Option<Image>; 2],
}
fn pipe(pl: &mut Pipelines) -> Option<Pipe> {
    let file = "own_screens.slang";
    pl.own().made.contains_key(file).then(|| pl.compute(file, "own_screens"))
}
impl Screens {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pipe(pl), was: [None, None] }
    }
    /// Das Spiel hat inzwischen einen solchen Shader bekommen
    pub fn want(&mut self, pl: &mut Pipelines) -> Result<()> {
        if self.pipe.is_none() {
            self.pipe = pipe(pl);
            if self.pipe.is_some() {
                pl.refresh()?;
            }
        }
        Ok(())
    }
    /// `visible`: Liste der Cluster, auf die das Bild der Dreiecke zeigt. [`ScreenAt::After`]: das Bild ist entwickelt
    /// und hat seine volle Größe
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, at: ScreenAt, visible: u64) -> Result<()> {
        let Some(pipe) = self.pipe else { return Ok(()) };
        let mine = || x.v.screens.iter().enumerate().filter(|s| s.1.at == at);
        if mine().next().is_none() {
            return Ok(());
        }
        let after = at == ScreenAt::After;
        let img = if after { &x.t.full.ldr } else { &x.t.hdr[x.cur] };
        let [w, h] = [img.w(), img.h()];
        let was = &mut self.was[after as usize];
        if was.as_ref().is_none_or(|i| [i.w(), i.h()] != [w, h] || i.format != img.format) {
            *was = Some(cmd.gpu.image(&ImageDesc::d2("before screen", img.format, w, h).storage())?);
        }
        let Some(was) = was.as_ref() else { return Ok(()) };
        cmd.scope("screen shaders of the game", |cmd| {
            let (depth, normals, t) = (&x.t.depth[x.cur], &x.t.normal[x.cur], x.t);
            let things: Vec<u32> = x.v.instances.iter().take(MAX_INST as usize).map(known).collect();
            let list = if things.is_empty() { 0 } else { cmd.data(&things) };
            cmd.sampled(&[&t.motion, &t.albedo, &t.material, &t.vis]);
            for (k, s) in mine() {
                cmd.blit(img, was);
                cmd.sampled(&[was, depth, normals]).storage(&[img]);
                let push = Push {
                    f: x.f,
                    expo: if after { 0 } else { x.expo },
                    visible,
                    things: list,
                    image: was.tex,
                    dest: img.rw[0],
                    depth: depth.tex,
                    normals: normals.tex,
                    motion: t.motion.tex,
                    albedo: t.albedo.tex,
                    material: t.material.tex,
                    vis: t.vis.tex,
                    size: [w, h],
                    row: x.looks[3] + k as u32,
                    strength: s.strength,
                    count: things.len() as u32,
                    pad: 0,
                };
                cmd.dispatch_px(x.pl.get(pipe), &push, w, h);
            }
        });
        Ok(())
    }
}
