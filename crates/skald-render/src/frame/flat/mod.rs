//! Ein Bild einer 2D-Szene. Eigener Ablauf mit eigenen Bildern: Von den Schritten für 3D läuft keiner, und keins ihrer
//! Zwischenbilder belegt Speicher.
pub(super) mod art;
mod finish;
mod glow;
mod light;
mod paint;
mod targets;

use super::{snap::Snap, ui::Ui};
use crate::{FlatView, Look, View};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Gpu, HdrSpace, Image, Pipelines};
use targets::Targets;

/// Gegenstück: `Flat` in shaders/flat_types.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FlatGpu {
    half: [f32; 2],
    size: [f32; 2],
    texels: f32,
    time: f32,
    pixel: u32,
    lit: u32,
    ambient: [f32; 3],
    soak: f32,
    haze: [f32; 3],
    air: f32,
    light: [u32; 3],
    mask: u32,
    bounce: f32,
    steps: u32,
    around: u32,
    count: u32,
    back: [[f32; 4]; 4],
    span: [f32; 2],
    halo: [f32; 2],
}
const NONE: u32 = u32::MAX;

/// Was nicht zur Szene gehört: Schrift, Nummer des Bildes, Geschmack des Spielers, Farbraum des Bildschirms
pub struct Set<'a> {
    pub font: u32,
    pub n: u64,
    pub look: &'a Look,
    pub hdr: Option<HdrSpace>,
}
/// Was die Schritte sehen dürfen
struct Ctx<'a> {
    s: &'a Set<'a>,
    v: &'a View,
    w: &'a FlatView,
    t: &'a Targets,
    pl: &'a Pipelines,
    /// Adresse von [`FlatGpu`]
    f: u64,
}

pub struct Flat {
    art: art::Gallery,
    light: light::Light,
    glow: glow::Glow,
    pub paint: paint::Paint,
    finish: finish::Finish,
    ui: Ui,
    pub snap: Snap,
    t: Option<Targets>,
}
impl Flat {
    /// Meldet nur die Pipelines an, die 2D braucht
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            art: Default::default(),
            light: light::Light::new(gpu, pl)?,
            glow: glow::Glow::new(pl),
            paint: paint::Paint::new(pl),
            finish: finish::Finish::new(pl),
            ui: Ui::new(pl),
            snap: Default::default(),
            t: None,
        })
    }
    /// Das fertige Bild
    pub fn picture(&self) -> Option<&Image> {
        self.t.as_ref().map(|t| &t.ldr)
    }
    /// Ist das Bild für einen HDR-Bildschirm?
    pub fn wide(&self) -> bool {
        self.t.as_ref().is_some_and(|t| t.want.wide)
    }
    /// Größe, in der die Bilder gezeichnet werden
    pub fn size(&self) -> [u32; 2] {
        self.t.as_ref().map_or([0; 2], |t| t.size)
    }
    /// Zwischenbilder freigeben, wenn das Spiel wieder in 3D weitergeht
    pub fn rest(&mut self) {
        self.t = None;
    }
    pub fn record(
        &mut self,
        cmd: &mut Cmd,
        pl: &mut Pipelines,
        v: &View,
        w: &FlatView,
        out: [u32; 2],
        s: &Set,
    ) -> Result<()> {
        let want = targets::Want::new(w, out, s.hdr.is_some());
        if self.t.as_ref().is_none_or(|t| t.want != want) {
            self.t = Some(Targets::new(&cmd.gpu, want)?);
        }
        self.paint.effects(pl, &w.effects)?;
        let ids = cmd.scope("pictures", |cmd| self.art.fetch(cmd, &w.art, s.n))?;
        let f = cmd.data(&[data(v, w, self.t.as_ref().unwrap())]);
        if self.paint.needs_behind(&Ctx { s, v, w, t: self.t.as_ref().unwrap(), pl, f }) {
            self.t.as_mut().unwrap().need_behind(&cmd.gpu)?;
        }
        let t = self.t.as_ref().unwrap();
        let x = Ctx { s, v, w, t, pl, f };
        let lists = self.paint.lists(cmd, &x, &ids);
        if w.lit {
            cmd.scope("light", |cmd| self.light.record(cmd, &x));
            if w.bounce > 0.0 {
                cmd.scope("glow", |cmd| self.glow.record(cmd, &x, &self.paint, &lists));
            }
        }
        cmd.scope("sprites", |cmd| self.paint.record(cmd, &x, &lists));
        cmd.scope("post", |cmd| {
            self.finish.record(cmd, &x);
            self.snap.record(cmd, &t.ldr, s.n)
        })?;
        cmd.scope("ui", |cmd| {
            self.ui.renew(cmd, v)?;
            self.ui.over(cmd, pl, v, s.font, &t.ldr, t.want.wide);
            self.finish.display(cmd, &x);
            anyhow::Ok(())
        })
    }
}
fn data(v: &View, w: &FlatView, t: &Targets) -> FlatGpu {
    let size = t.size.map(|s| s as f32);
    FlatGpu {
        half: size.map(|s| s * 0.5 / w.fit.texels),
        size,
        texels: w.fit.texels,
        time: v.time,
        pixel: w.fit.pixel as u32,
        lit: w.lit as u32,
        ambient: w.ambient,
        soak: w.soak,
        haze: w.haze,
        air: w.air,
        light: [0, 1, 2].map(|i| t.light[i].tex),
        mask: t.mask.tex,
        bounce: w.bounce,
        steps: w.light_steps,
        around: (w.lit && w.bounce > 0.0) as u32,
        count: w.sprites.len() as u32,
        back: w.back.map(|c| [c[0], c[1], c[2], 1.0]),
        span: [0.0, 1.0],
        halo: [t.halo.emit.w() as f32, t.halo.emit.h() as f32],
    }
}
