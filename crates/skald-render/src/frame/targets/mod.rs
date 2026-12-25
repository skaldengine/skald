//! Die Zwischenbilder eines Rahmens. Sie wechseln mit der Größe von Fenster und Renderauflösung.
mod rays;

pub use rays::{RayImages, Read};

use super::{
    framegen::Between,
    glass,
    pipes::{D32, F16, MASK},
    upscale::{FsrSet, Method},
};
use anyhow::Result;
use skald_gpu::{Gpu, Image, ImageDesc, vk};

/// So oft wird das Helle halbiert
const STEPS: u32 = 6;

pub struct Targets {
    pub inner: Inner,
    pub out: [u32; 2],
    pub full: Full,
}
/// Bilder in Renderauflösung. Eine neue Größe kann neben dem laufenden Spiel entstehen.
pub struct Inner {
    pub res: [u32; 2],
    pub depth: [Image; 2],
    /// Je Pixel das vorderste Dreieck: Platz in der Clusterliste und Nummer darin
    pub vis: Image,
    pub motion: Image,
    pub hzb: Image,
    pub hdr: [Image; 2],
    /// Wo dem alten Bild wenig zu glauben ist, siehe shaders/mask.slang
    pub mask: Image,
    pub surface: Option<Image>,
    pub rays: Option<RayImages>,
    pub fsr: Option<FsrSet>,
    /// Nur in Szenen mit Wasser: Tiefe, Strömung, Normale, Lage im Band, Bild ohne Wasser
    pub water: Option<[Image; 5]>,
    /// Nur in Szenen mit Durchsichtigem
    pub glass: Option<glass::Images>,
    pub late: Late,
}
/// Was erst nach dem Hochskalieren gebraucht wird, in Ausgabegröße. Es liegt im selben Speicher wie `noisy` und `work[0]`,
/// die nach dem Entrauschen niemand mehr liest, und wie die Bilder des Wassers, die erst danach entstehen
pub struct Late {
    pub dof: Image,
    pub bloom: Vec<Image>,
    pub bloom_up: Vec<Image>,
}

impl std::ops::Deref for Targets {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.inner
    }
}

/// Bilder in Ausgabegröße. Sie überleben eine neue Renderauflösung.
pub struct Full {
    pub taa: [Image; 2],
    /// Eigenes Hochskalieren: wie lange Dünnes noch stehen bleibt, und wie hell es war
    pub lock: [Image; 2],
    pub ldr: Image,
    /// `ldr` fasst mehr als 0 bis 1, für HDR
    pub wide: bool,
    /// Nur wenn Zwischenbilder entstehen
    pub between: Option<Between>,
}

/// Was `Inner` können soll
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Want {
    pub res: [u32; 2],
    pub out: [u32; 2],
    pub wet: bool,
    pub glass: bool,
    pub fsr: bool,
    pub rays: bool,
}
impl Want {
    pub fn new(out: [u32; 2], [wet, glass]: [bool; 2], scale: f32, method: Method, rays: bool) -> Self {
        Self { res: inner(out, scale), out, wet, glass, fsr: method == Method::Fsr, rays }
    }
}

/// Renderauflösung zu einer Ausgabegröße
pub fn inner(out: [u32; 2], scale: f32) -> [u32; 2] {
    let s = scale.clamp(0.33, 1.0);
    [((out[0] as f32 * s) as u32).next_multiple_of(8), ((out[1] as f32 * s) as u32).next_multiple_of(4)]
}

impl Targets {
    pub fn new(g: &Gpu, w: Want, wide: bool) -> Result<Self> {
        Ok(Self { inner: Inner::new(g, w)?, out: w.out, full: Full::new(g, w.out, wide)? })
    }
    /// Andere Renderauflösung, oder jetzt mit Wasser
    pub fn swap(&mut self, g: &Gpu, new: Inner) {
        let mut old = std::mem::replace(&mut self.inner, new);
        if let (Some(a), Some(b)) = (&self.inner.fsr, old.fsr.take()) {
            a.inherit(g, b);
        }
        old.free(g);
    }
    pub fn free(self, g: &Gpu) {
        self.inner.free(g);
        let f = self.full;
        f.between.into_iter().for_each(|b| b.free(g));
        let all = std::iter::once(f.ldr).chain(f.taa).chain(f.lock);
        all.for_each(|i| g.destroy_image(i));
    }
}

impl Inner {
    pub fn new(g: &Gpu, want: Want) -> Result<Self> {
        let (res, [w, h]) = (want.res, want.res);
        let pw = |v: u32| if v.is_power_of_two() { v } else { v.next_power_of_two() / 2 };
        let (hw, hh) = (pw(w), pw(h));
        let mips = hw.max(hh).ilog2() + 1;
        let [noisy, first, water, late] = in_turn(g, want)?;
        let motion = if want.rays { vk::Format::R16G16_SFLOAT } else { F16 };
        Ok(Self {
            res,
            depth: [
                g.image(&ImageDesc::d2("depth", D32, w, h).depth())?,
                g.image(&ImageDesc::d2("depth", D32, w, h).depth())?,
            ],
            vis: g.image(&ImageDesc::d2("visibility", vk::Format::R32_UINT, w, h).color())?,
            motion: g.image(&ImageDesc::d2("motion", motion, w, h).color().storage())?,
            hzb: g.image(&ImageDesc::d2("hzb", vk::Format::R32_SFLOAT, hw, hh).mips(mips).storage())?,
            hdr: [
                g.image(&ImageDesc::d2("hdr", F16, w, h).storage().color())?,
                g.image(&ImageDesc::d2("hdr", F16, w, h).storage().color())?,
            ],
            mask: g.image(&ImageDesc::d2("mask", MASK, w, h).storage().color())?,
            surface: if want.rays { None } else { Some(surface(g, w, h)?) },
            rays: if want.rays { Some(RayImages::new(g, res, noisy, first)?) } else { None },
            fsr: if want.fsr { Some(FsrSet::new(g, res, want.out)?) } else { None },
            water: want.wet.then(|| exact(water)),
            glass: if want.glass { Some(glass::Images::new(g, w, h)?) } else { None },
            late: Late::new(late),
        })
    }

    /// Passt es zu dem, was gebraucht wird? Mehr schadet nicht
    pub fn fits(&self, w: Want) -> bool {
        let some = (self.water.is_some() || !w.wet) && (self.glass.is_some() || !w.glass);
        // Eine andere Ausgabe kann dieselbe Renderauflösung ergeben, weil die gerundet ist
        let same = self.res == w.res && self.late.dof.size[..2] == w.out;
        same && some && self.fsr.is_some() == w.fsr && self.rays.is_some() == w.rays
    }
    pub fn read(&self, cur: usize) -> Read {
        self.rays.as_ref().map(|r| r.read(cur)).unwrap_or_default()
    }

    pub fn free(self, g: &Gpu) {
        self.rays.into_iter().for_each(|r| r.free(g));
        self.fsr.into_iter().for_each(|f| f.free(g));
        let mut all = vec![self.vis, self.motion, self.hzb, self.mask];
        all.extend(self.surface);
        all.extend(self.depth);
        all.extend(self.hdr);
        all.extend(self.water.into_iter().flatten());
        self.glass.into_iter().for_each(|i| i.free(g));
        all.extend(std::iter::once(self.late.dof).chain(self.late.bloom).chain(self.late.bloom_up));
        all.into_iter().for_each(|i| g.destroy_image(i));
    }
}

impl Full {
    fn new(g: &Gpu, out: [u32; 2], wide: bool) -> Result<Self> {
        let full = |n: &str| g.image(&ImageDesc::d2(n, F16, out[0], out[1]).storage());
        let lock = || g.image(&ImageDesc::d2("taa lock", MASK, out[0], out[1]).storage());
        Ok(Self {
            taa: [full("taa")?, full("taa")?],
            lock: [lock()?, lock()?],
            ldr: {
                let f = if wide { F16 } else { vk::Format::R8G8B8A8_UNORM };
                g.image(&ImageDesc::d2("ldr", f, out[0], out[1]).storage().color())?
            },
            wide,
            between: None,
        })
    }
}

/// Bilder, die sich denselben Speicher teilen: das Verrauschte und das erste Paar beim Entrauschen, dann das Wasser, dann
/// alles nach dem Hochskalieren. Jede Gruppe beginnt mit [`skald_gpu::Cmd::anew`]
fn in_turn(g: &Gpu, want: Want) -> Result<[Vec<Image>; 4]> {
    let [w, h] = want.res;
    let store = |n, f| ImageDesc::d2(n, f, w, h).storage();
    let trio = |n| [store(n, F16), store(n, F16), store(n, vk::Format::R16G16_SFLOAT)];
    let light: Vec<_> = trio("noisy").into_iter().chain(trio("work a")).collect();
    let color = |n, f| ImageDesc::d2(n, f, w, h).color();
    let water = vec![
        ImageDesc::d2("water depth", D32, w, h).depth(),
        color("water flow", F16),
        color("water normal", F16),
        color("water uv", vk::Format::R32G32B32A32_SFLOAT),
        store("dry", F16),
    ];
    let [ow, oh] = want.out;
    let late =
        std::iter::once(ImageDesc::d2("dof", F16, ow, oh).storage()).chain(["bloom", "bloom up"].into_iter().flat_map(
            |n| (1..=STEPS).map(move |k| ImageDesc::d2(n, F16, (ow >> k).max(2), (oh >> k).max(2)).storage()),
        ));
    let light = if want.rays { light } else { vec![] };
    let groups = [light, if want.wet { water } else { vec![] }, late.collect()];
    let mut all = g.images_in_turn("shared pictures", &groups)?.into_iter();
    let mut next = || all.next().unwrap_or_default();
    let mut noisy = next();
    let first = noisy.split_off(noisy.len() / 2);
    Ok([noisy, first, next(), next()])
}
fn surface(g: &Gpu, w: u32, h: u32) -> Result<Image> {
    g.image(&ImageDesc::d2("surface", vk::Format::R8G8B8A8_UNORM, w, h).storage())
}
fn exact<const N: usize>(all: Vec<Image>) -> [Image; N] {
    all.try_into().unwrap_or_else(|v: Vec<_>| panic!("{} images instead of {N}", v.len()))
}
impl Late {
    /// In der Reihenfolge aus [`in_turn`]
    fn new(all: Vec<Image>) -> Self {
        let mut all = all.into_iter();
        let dof = all.next().expect("depth of field has an image");
        let bloom = all.by_ref().take(STEPS as usize).collect();
        Self { dof, bloom, bloom_up: all.collect() }
    }
    pub fn all(&self) -> Vec<&Image> {
        std::iter::once(&self.dof).chain(&self.bloom).chain(&self.bloom_up).collect()
    }
}
