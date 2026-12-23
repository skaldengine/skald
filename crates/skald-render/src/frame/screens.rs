//! Schritte des Spiels über das ganze Bild, `[[screen]]` in der Szene: vor dem Hochrechnen im Licht der Szene, oder
//! danach in fertigen Farben. Wer nicht zu sehen ist, steht nicht in der Liste und kostet nichts.
use super::Ctx;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Image, ImageDesc, Pipe, Pipelines};

/// Gegenstück: `Push` in shaders/own_screen_step.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    expo: u64,
    image: u32,
    dest: u32,
    depth: u32,
    normals: u32,
    size: [u32; 2],
    row: u32,
    strength: f32,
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
    /// `after`: das Bild ist entwickelt und hat seine volle Größe
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, after: bool) -> Result<()> {
        let Some(pipe) = self.pipe else { return Ok(()) };
        let mine = || x.v.screens.iter().enumerate().filter(|s| s.1.after == after);
        if mine().next().is_none() {
            return Ok(());
        }
        let img = if after { &x.t.full.ldr } else { &x.t.hdr[x.cur] };
        let [w, h] = [img.w(), img.h()];
        let was = &mut self.was[after as usize];
        if was.as_ref().is_none_or(|i| [i.w(), i.h()] != [w, h] || i.format != img.format) {
            *was = Some(cmd.gpu.image(&ImageDesc::d2("before screen", img.format, w, h).storage())?);
        }
        let Some(was) = was.as_ref() else { return Ok(()) };
        cmd.scope("screen shaders of the game", |cmd| {
            let (depth, normals) = (&x.t.depth[x.cur], &x.t.normal[x.cur]);
            for (k, s) in mine() {
                cmd.blit(img, was);
                cmd.sampled(&[was, depth, normals]).storage(&[img]);
                let push = Push {
                    f: x.f,
                    expo: if after { 0 } else { x.expo },
                    image: was.tex,
                    dest: img.rw[0],
                    depth: depth.tex,
                    normals: normals.tex,
                    size: [w, h],
                    row: x.looks[3] + k as u32,
                    strength: s.strength,
                };
                cmd.dispatch_px(x.pl.get(pipe), &push, w, h);
            }
        });
        Ok(())
    }
}
