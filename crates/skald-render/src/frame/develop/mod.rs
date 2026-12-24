//! Entwicklung des Bildes nach dem Hochskalieren: Belichtung (im Ganzen und örtlich), Farbtabelle, Streulicht,
//! Unschärfe. Was davon ein Bild nicht braucht, kostet es nichts.
mod data;
mod glare;
mod grade;
mod lens;
mod local;
mod probe;

use super::{Ctx, targets::Late};
use crate::View;
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use data::{DevelopGpu, Recipe, curves};
use skald_gpu::{Buffer, Cmd, Gpu, Image, Pipe, Pipelines};
use std::{collections::HashMap, sync::Arc};

pub const FILE: &str = "develop.slang";

/// Gegenstück: `Push` in shaders/develop_types.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    d: u64,
    expo: u64,
    src: u32,
    dst: u32,
    aux: u32,
    extra: u32,
    size: [f32; 2],
    src_size: [f32; 2],
    texel: [f32; 2],
    amount: f32,
    mode: u32,
    dst2: u32,
    depth: u32,
    probe: u64,
}

pub struct Develop {
    meter: Pipe,
    /// Belichtung, die sich träge anpasst
    pub expo: Buffer,
    grade: grade::Grade,
    glare: glare::Glare,
    local: local::Local,
    lens: lens::Lens,
    probe: probe::Meter,
}
/// Was für dieses Bild feststeht
pub struct Plate {
    data: DevelopGpu,
}

impl Develop {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            meter: pl.compute(FILE, "meter"),
            expo: gpu.buffer_with("expo", &[0f32; 4])?,
            grade: grade::Grade::new(gpu, pl)?,
            glare: glare::Glare::new(gpu, pl)?,
            local: local::Local::new(pl),
            lens: lens::Lens::new(pl),
            probe: probe::Meter::new(gpu, pl)?,
        })
    }
    /// Platz schaffen, bevor das Bild beginnt. `blur`: Tiefenschärfe ist erlaubt. `live`: Ihr Platz darf ein paar Bilder
    /// später kommen
    pub fn fit(&mut self, gpu: &Arc<Gpu>, v: &View, out: [u32; 2], blur: bool, live: bool) -> Result<()> {
        self.local.fit(gpu, out)?;
        self.glare.fit(gpu, out)?;
        self.lens.fit(gpu, out, blur && lens::wanted(v), live)
    }

    /// Farbtabelle backen, falls sich etwas geändert hat, und die Werte für alle folgenden Schritte festlegen
    pub fn begin(&mut self, cmd: &Cmd, x: &Ctx, luts: &HashMap<String, (u32, u64)>) -> Plate {
        let recipe = Recipe::new(&x.v.env, luts);
        let curves = curves(&x.v.env);
        let mut data = DevelopGpu::new(cmd, x.v, recipe, &curves);
        data.table = self.grade.img.tex;
        self.grade.bake(cmd, x, &recipe, &curves, cmd.data(&[data]));
        self.glare.paint(cmd, x, &mut data);
        Plate { data }
    }
    /// Tiefenschärfe. Rückgabe: das Bild, mit dem es weitergeht
    pub fn focus<'a>(&'a self, cmd: &mut Cmd, x: &Ctx<'a>, p: &Plate, src: &'a Image, to: &'a Image) -> &'a Image {
        self.lens.record(cmd, x, &self.push(cmd, x, p), src, to)
    }
    /// Helligkeit messen, dann hell und dunkel gegeneinander ausgleichen
    pub fn expose(&self, cmd: &mut Cmd, x: &Ctx, p: &mut Plate, t: &Late, n: u64) {
        cmd.scope("exposure", |cmd| {
            let q = self.push(cmd, x, p);
            let src = &t.bloom[2];
            cmd.sampled(&[src]);
            cmd.dispatch(x.pl.get(self.meter), &Push { src: src.tex, ..q }, [1, 1, 1]);
            self.probe.record(cmd, x, &q, &t.bloom[1], n);
            cmd.barrier();
            p.data.local_map = self.local.record(cmd, x, &q, &t.bloom[1]);
        });
    }
    /// Wie sich die Figur aus [`View::probe`] vom Hintergrund abhebt, siehe `probe.rs`
    pub fn contrast(&self, n: u64) -> Option<(u32, f32)> {
        self.probe.read(n)
    }
    pub fn glare(&self, cmd: &mut Cmd, x: &Ctx, p: &mut Plate, t: &Late) {
        let q = self.push(cmd, x, p);
        self.glare.record(cmd, x, &q, &mut p.data, t);
    }
    /// Adresse von `Develop` für den letzten Schritt
    pub fn finish(&self, cmd: &Cmd, p: &Plate) -> u64 {
        cmd.sampled(&[&self.grade.img]);
        cmd.data(&[p.data])
    }

    fn push(&self, cmd: &Cmd, x: &Ctx, p: &Plate) -> Push {
        Push { f: x.f, d: cmd.data(&[p.data]), expo: self.expo.addr, depth: x.t.depth[x.cur].tex, ..Zeroable::zeroed() }
    }
}
fn size(i: &Image) -> [f32; 2] {
    [i.w() as f32, i.h() as f32]
}
/// Größe einer Stufe
fn mip(i: &Image, m: u32) -> [u32; 2] {
    [(i.w() >> m).max(1), (i.h() >> m).max(1)]
}
