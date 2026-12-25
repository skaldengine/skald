//! Licht in der Haut: Es wandert ein paar Millimeter, bevor es wieder austritt. Kostet nur etwas, wenn Haut da ist.
use super::{
    Ctx, Inner, RayImages,
    pipes::{F16, ids},
};
use anyhow::{Context, Result};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines};
use std::{sync::Arc, thread::JoinHandle};

/// Auf der Haut angekommenes und in ihr verteiltes Licht
type Pair = [Image; 2];

pub struct Skin {
    gather: Pipe,
    spread: Pipe,
    img: Option<([u32; 2], Pair)>,
    /// Bilder für eine neue Größe entstehen neben dem Spiel
    coming: Option<JoinHandle<Result<([u32; 2], Pair)>>>,
}
impl Skin {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "skin_light.slang";
        Self { gather: pl.compute(file, "gather"), spread: pl.compute(file, "spread"), img: None, coming: None }
    }
    /// `need`: Es gibt Haut in der Szene. `live`: Das Spiel läuft und darf nicht warten
    pub fn prepare(&mut self, gpu: &Arc<Gpu>, t: &Inner, need: bool, live: bool) -> Result<()> {
        if let Some(job) = self.coming.take_if(|j| !live || j.is_finished()) {
            let new = job.join().ok().context("preparing the skin crashed")??;
            self.img.replace(new).into_iter().flat_map(|o| o.1).for_each(|i| gpu.destroy_image(i));
        }
        let res = t.res;
        if !need || self.coming.is_some() || self.img.as_ref().is_some_and(|i| i.0 == res) {
            return Ok(());
        }
        let g = gpu.clone();
        let make = move || {
            let one = |n| g.image(&ImageDesc::d2(n, F16, res[0], res[1]).storage());
            Ok((res, [one("skin light")?, one("skin spread")?]))
        };
        if live {
            self.coming = Some(std::thread::spawn(make));
        } else {
            self.img.replace(make()?).into_iter().flat_map(|o| o.1).for_each(|i| gpu.destroy_image(i));
        }
        Ok(())
    }
    fn ready(&self, t: &Inner) -> Option<&Pair> {
        self.img.as_ref().filter(|i| i.0 == t.res).map(|i| &i.1)
    }
    /// Das Ergebnis für composite.slang. Ohne Bilder rechnet es die Haut ohne Streuung
    pub fn tex(&self, t: &Inner, seen: bool) -> u32 {
        self.ready(t).filter(|_| seen).map_or(u32::MAX, |i| i[1].tex)
    }
    pub fn record(&self, cmd: &mut Cmd, x: &Ctx, g: &RayImages) {
        let Some([raw, out]) = self.ready(x.t).filter(|_| x.skin != u32::MAX) else { return };
        let (t, lit) = (x.t, &g.work[1]);
        let q = |src: u32, dst: u32| {
            let i = [t.depth[x.cur].tex, g.normal[x.cur].tex, g.material.tex, g.albedo.tex];
            ids(x.f, &[i[0], i[1], i[2], i[3], lit[0].tex, lit[1].tex, lit[2].tex, src, dst])
        };
        cmd.scope("skin", |cmd| {
            cmd.sampled(&lit.each_ref()).storage(&[raw]);
            cmd.dispatch_px(x.pl.get(self.gather), &q(0, raw.rw[0]), t.res[0], t.res[1]);
            cmd.sampled(&[raw]).storage(&[out]);
            cmd.dispatch_px(x.pl.get(self.spread), &q(raw.tex, out.rw[0]), t.res[0], t.res[1]);
            cmd.sampled(&[out]);
        });
    }
}
