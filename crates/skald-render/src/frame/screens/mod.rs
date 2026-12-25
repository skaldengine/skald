//! Schritte des Spiels über das ganze Bild, `[[screen]]` in der Szene: auf allem Festen, vor dem Hochrechnen im Licht der
//! Szene, oder danach in fertigen Farben. Wer nicht zu sehen ist, steht nicht in der Liste und kostet nichts. Ein Schritt
//! mit `picture` schreibt in ein eigenes Bild, das alle nach ihm lesen, siehe `pictures.rs`.
mod pictures;
pub(super) mod watch;

use super::Ctx;
use crate::{Instance, MAX_INST, ScreenAt, ScreenView, View, own::Grids};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use pictures::Pictures;
use skald_gpu::{Cmd, Image, ImageDesc, Pipe, Pipelines};
use watch::{Watch, title};

/// Gegenstücke: `STEP_…` in shaders/own_screen_step.slang
const FIRST: u32 = 1;
const DRAW: u32 = 2;
const WIDE: u32 = 4;
const NONE: u32 = u32::MAX;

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
    flags: u32,
    /// Eigenes Bild nach dem letzten Durchgang
    mine: u32,
    sun: u32,
    around: u32,
    mirror: u32,
    turn: u32,
    turns: u32,
}
/// Was ein Schritt über ein Ding wissen kann: seine Nummer in der Welt, darüber die Marke, die das Spiel ihm gibt
fn known(i: &Instance) -> u32 {
    i.id & 0xff_ffff | (i.mark as u32) << 24
}
pub struct Screens {
    pipe: Option<Pipe>,
    /// Das Bild vor einem Schritt, für beide Stellen
    was: [Option<Image>; 2],
    pictures: Pictures,
    watch: Watch,
}
fn pipe(pl: &mut Pipelines) -> Option<Pipe> {
    let file = "own_screens.slang";
    pl.own().made.contains_key(file).then(|| pl.compute(file, "own_screens"))
}
impl Screens {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pipe(pl), was: [None, None], pictures: Pictures::default(), watch: Watch::default() }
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
    /// Eigene Bilder anlegen, bevor die Tabelle der Werte entsteht. `whole`: das Bild in Renderauflösung und am Ende
    pub fn plan(&mut self, cmd: &Cmd, v: &View, whole: [[u32; 2]; 2], live: bool, rows: &mut Grids) -> Result<()> {
        for s in v.screens.iter().filter(|s| s.limit > 0.0) {
            let title = title("screen", &s.name);
            let ms = cmd.gpu.timings.lock().iter().find(|t| t.0 == title).map(|t| t.1);
            // Ein Bild fürs Album sieht auf jeder Karte gleich aus
            let shrinks = live && s.picture.is_some_and(|p| p.is_part());
            if let Some(said) = self.watch.note(&title, s.limit, ms, shrinks) {
                log::warn!("{said}");
            }
        }
        self.pictures.plan(cmd, v, whole, &self.watch, rows)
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
        let draws = mine().any(|s| s.1.picture.is_none());
        if draws && was.as_ref().is_none_or(|i| [i.w(), i.h()] != [w, h] || i.format != img.format) {
            *was = Some(cmd.gpu.image(&ImageDesc::d2("before screen", img.format, w, h).storage())?);
        }
        let (depth, t, g) = (&x.t.depth[x.cur], x.t, x.t.read(x.cur));
        let things: Vec<u32> = x.v.instances.iter().take(MAX_INST as usize).map(known).collect();
        let list = if things.is_empty() { 0 } else { cmd.data(&things) };
        let mut read = vec![&t.motion];
        read.extend(t.rays.iter().flat_map(|r| [&r.albedo, &r.material]));
        read.extend([&t.vis, depth]);
        read.extend(t.rays.iter().flat_map(|r| std::iter::once(&r.normal[x.cur]).chain(&r.work[1])));
        cmd.sampled(&read);
        let push = |k: usize, s: &ScreenView| Push {
            f: x.f,
            expo: if after { 0 } else { x.expo },
            visible,
            things: list,
            image: img.tex,
            dest: img.rw[0],
            depth: depth.tex,
            normals: g.normal,
            motion: t.motion.tex,
            albedo: g.albedo,
            material: g.material,
            vis: t.vis.tex,
            size: [w, h],
            row: x.looks[3] + k as u32,
            strength: s.strength,
            count: things.len() as u32,
            flags: 0,
            mine: NONE,
            sun: g.sun,
            around: g.around,
            mirror: g.mirror,
            turn: 0,
            turns: s.repeat.max(1),
        };
        for (k, s) in mine() {
            let (all, turns) = (push(k, s), s.repeat.max(1));
            if s.picture.is_some() {
                let Some(p) = self.pictures.get(&s.name) else { continue };
                cmd.scope_as(&title("screen", &s.name), |cmd| {
                    cmd.sampled(&[img]);
                    for turn in 0..turns {
                        let (from, to) = if turn % 2 == 0 { (&p.front, &p.back) } else { (&p.back, &p.front) };
                        cmd.sampled(&[from]).storage(&[to]);
                        let first = if p.fresh && turn == 0 { FIRST } else { 0 };
                        let flags = DRAW | first | if p.is_wide() { WIDE } else { 0 };
                        let size = [to.w(), to.h()];
                        let q = Push { dest: to.rw[0], mine: from.tex, size, flags, turn, ..all };
                        cmd.dispatch_px(x.pl.get(pipe), &q, size[0], size[1]);
                    }
                    p.settle(cmd, turns);
                });
                continue;
            }
            let Some(was) = self.was[after as usize].as_ref() else { continue };
            cmd.scope_as(&title("screen", &s.name), |cmd| {
                for turn in 0..turns {
                    cmd.blit(img, was);
                    cmd.sampled(&[was]).storage(&[img]);
                    cmd.dispatch_px(x.pl.get(pipe), &Push { image: was.tex, turn, ..all }, w, h);
                }
            });
        }
        Ok(())
    }
}

/// Die Karte liest genau so viele Bytes, und mehr als 128 darf niemand schicken
#[test]
fn the_push_fits() {
    assert_eq!(std::mem::size_of::<Push>(), 112);
}
