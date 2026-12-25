//! Durchsichtiges: Glas, Eis, Flüssigkeiten, Schleier. Gezeichnet wird es nicht, Strahlen finden es. Steht nichts davon
//! in der Szene, läuft hier nichts.
mod beams;
mod scan;

pub use scan::{Seen, scan};

use super::{Ctx, RayImages, fog::Fog, mips::mips, pipes::F16};
use crate::gpu_types::FrameGpu;
use anyhow::Result;
use beams::Beams;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Gpu, Image, ImageDesc, Pipe, PipeDesc, Pipelines, vk};

/// Bilder in Renderauflösung, nur in Szenen mit Durchsichtigem
pub struct Images {
    /// Das Bild ohne Glas, nach unten immer unschärfer
    back: Image,
    /// Abstand der vordersten Fläche, unter 0: nur hinter dem Wasserspiegel, 0: keine
    pub near: Image,
    /// Wie wenig dem alten Bild zu trauen ist
    mask: Image,
    /// Farbe des Sonnenlichts, dieses und letztes Bild
    tint: [Image; 2],
    /// Licht in Trübem und auf Staub, über die Zeit gemittelt
    glow: [Image; 2],
    /// Kacheln, in denen etwas steht: davor drei Zahlen für den Aufruf
    tiles: Buffer,
}
impl Images {
    pub fn new(g: &Gpu, w: u32, h: u32) -> Result<Self> {
        let sto = |n: &str, f| g.image(&ImageDesc::d2(n, f, w, h).storage());
        Ok(Self {
            back: g.image(&ImageDesc::d2("glass back", F16, w, h).mips(7).storage())?,
            near: sto("glass depth", vk::Format::R32_SFLOAT)?,
            mask: sto("glass mask", vk::Format::R8_UNORM)?,
            tint: [sto("glass tint", vk::Format::R8G8B8A8_UNORM)?, sto("glass tint", vk::Format::R8G8B8A8_UNORM)?],
            glow: [sto("glass glow", F16)?, sto("glass glow", F16)?],
            tiles: g.gpu_buffer("glass tiles", 16 + 4 * w.div_ceil(8) as u64 * h.div_ceil(8) as u64)?,
        })
    }
    pub fn free(self, g: &Gpu) {
        g.destroy_buffer(self.tiles);
        let all = [self.back, self.near, self.mask].into_iter().chain(self.tint).chain(self.glow);
        all.for_each(|i| g.destroy_image(i));
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Set {
    depth: u32,
    normal: u32,
    albedo: u32,
    material: u32,
    motion_out: u32,
    hdr_out: u32,
    back: u32,
    back_mips: u32,
    near_out: u32,
    near: u32,
    water: u32,
    fog: u32,
    prev_hdr: u32,
    prev_depth: u32,
    mask_out: u32,
    tint_out: u32,
    tint_old: u32,
    motion: u32,
    sun: u32,
    react_out: u32,
    glow_out: u32,
    glow_old: u32,
    tiles: u64,
    grid: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    s: u64,
    beams: u64,
    behind: u32,
    id: u32,
    lo: [u32; 2],
    hi: [u32; 2],
    from: [f32; 3],
    size: f32,
    mid: [f32; 3],
    reach: f32,
    light: [f32; 3],
    pad: u32,
}

pub struct Glass {
    find: Pipe,
    shade: Pipe,
    tint: Pipe,
    beams: Beams,
    seen: Seen,
    /// `back` und `tint` stammen aus dem letzten Bild
    lasting: bool,
    /// Irgendwo kleben Aufkleber
    stuck: bool,
    /// `Seen::grid` dieses Bildes auf der Karte
    grid: u64,
}
impl Glass {
    pub fn new(pl: &mut Pipelines) -> Self {
        let file = "glass.slang";
        Self {
            find: pl.compute(file, "find"),
            shade: pl.later(PipeDesc::compute(file, "shade_glass")),
            tint: pl.compute(file, "tint"),
            beams: Beams::new(pl),
            seen: Seen::default(),
            lasting: false,
            stuck: false,
            grid: 0,
        }
    }
    pub fn rare(&self) -> [Pipe; 2] {
        [self.shade, self.beams.trace]
    }
    pub fn shift(&mut self) {
        self.beams.forget();
    }

    /// Vor allem anderen: Was steht wo?
    pub fn begin(&mut self, d: &mut FrameGpu, im: Option<&Images>, seen: Seen, cur: usize, stuck: bool) {
        (self.stuck, self.grid) = (stuck, 0);
        // Auch eine neue Renderauflösung bringt leere Bilder mit
        self.lasting &= d.reset == 0;
        self.seen = seen;
        (d.glass_tint, d.glass_depth, d.glass_mask) = (u32::MAX, u32::MAX, u32::MAX);
        let Some(im) = im.filter(|_| self.seen.n > 0) else {
            self.lasting = false;
            return;
        };
        d.glass_n = self.seen.n;
        if d.sun_color.iter().any(|c| *c > 0.0) {
            d.glass_tint = im.tint[cur].tex;
        }
        if self.seen.lo.is_some() {
            (d.glass_depth, d.glass_mask) = (im.near.tex, im.mask.tex);
        }
    }
    /// Gibt es Glas oder Aufkleber, die das Licht ändern?
    pub fn marks(&self) -> bool {
        self.stuck || self.seen.n > 0
    }
    /// Das letzte Bild ohne Glas davor, für indirektes Licht
    pub fn clean<'a>(&self, x: &Ctx<'a>) -> Option<&'a Image> {
        x.t.glass.as_ref().filter(|_| self.lasting).map(|i| &i.back)
    }
    /// Ist in diesem Bild etwas zu sehen?
    pub fn seen<'a>(&self, x: &Ctx<'a>) -> Option<&'a Images> {
        x.t.glass.as_ref().filter(|_| self.seen.lo.is_some())
    }
    /// Für alles, was fliegt: vorderste Fläche und ob es dahinter (1) oder davor (2) sein soll. 0: kein Glas zu sehen.
    /// Gegenstück: shaders/pane_side.slang
    pub fn side(&self, x: &Ctx, behind: bool) -> u32 {
        self.seen(x).map_or(0, |im| im.near.tex << 2 | if behind { 1 } else { 2 })
    }

    /// Sonnenlicht hinter Glas einfärben. Vor dem Zusammensetzen
    pub fn tint(&self, cmd: &mut Cmd, x: &Ctx, g: &RayImages) {
        let Some(im) = x.t.glass.as_ref().filter(|_| self.seen.n > 0 && x.v.env.sun_strength > 0.0) else { return };
        cmd.scope("glass light", |cmd| {
            cmd.sampled(&[&g.work[1][2], &im.tint[x.old]]).storage(&[&im.tint[x.cur]]);
            let p = Push { f: x.f, s: cmd.data(&[self.set(x, im, None, None)]), ..Zeroable::zeroed() };
            cmd.dispatch_px(x.pl.get(self.tint), &p, x.t.res[0], x.t.res[1]);
            cmd.sampled(&[&im.tint[x.cur]]);
        });
    }
    /// Lichtbündel auf dem fertigen Bild, dann die vordersten Flächen für die Partikel
    pub fn prepare(&mut self, cmd: &mut Cmd, x: &Ctx, fog: &Fog) {
        let Some(im) = x.t.glass.as_ref().filter(|_| self.seen.n > 0) else { return };
        self.grid = cmd.data(&self.seen.grid);
        let p = Push { f: x.f, s: cmd.data(&[self.set(x, im, None, Some(fog))]), ..Zeroable::zeroed() };
        self.beams.record(cmd, x, &self.seen.casters, &p);
        if self.seen.lo.is_some() {
            cmd.scope("glass find", |cmd| {
                cmd.storage(&[&im.mask]);
                self.find(cmd, x, im, p);
                cmd.sampled(&[&im.near]);
            });
        }
    }
    /// Was unter dem Wasserspiegel liegt. Mitten im Wasser, bevor es sein Bild dahinter nimmt
    pub fn behind(&self, cmd: &Cmd, x: &Ctx, fog: &Fog, water: &Image) {
        if self.seen(x).is_some() {
            cmd.sampled(&[water]);
            self.draw(cmd, x, fog, Some(water), 1);
        }
    }
    /// Alles vor dem Wasser und allem anderen
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fog: &Fog, wet: bool) {
        let fresh = !std::mem::take(&mut self.lasting);
        if self.seen(x).is_none() {
            return;
        }
        let water = x.t.water.as_ref().filter(|_| wet).map(|w| &w[0]);
        if let Some(im) = x.t.glass.as_ref().filter(|_| fresh) {
            im.glow.iter().for_each(|i| cmd.clear(i));
        }
        cmd.scope("glass", |cmd| self.draw(cmd, x, fog, water, 0));
        // Partikel, Hochskalieren und Tiefenschärfe lesen beides
        cmd.sampled(&x.t.glass.iter().flat_map(|i| [&i.near, &i.mask]).collect::<Vec<_>>());
        self.lasting = true;
    }

    fn draw(&self, cmd: &Cmd, x: &Ctx, fog: &Fog, water: Option<&Image>, behind: u32) {
        let Some(im) = &x.t.glass else { return };
        let (t, hdr) = (x.t, &x.t.hdr[x.cur]);
        let s = cmd.data(&[self.set(x, im, water, Some(fog))]);
        let p = Push { f: x.f, s, behind, id: 1, ..Zeroable::zeroed() };
        // Ohne Wasser davor gilt noch, was `prepare` gefunden hat
        if water.is_some() {
            self.find(cmd, x, im, p);
        }
        cmd.blit(hdr, &im.back);
        mips(cmd, &im.back);
        cmd.sampled(&[&im.back, &im.near, &t.depth[x.cur], &im.glow[x.old]]);
        cmd.storage(&[hdr, &t.motion, &im.mask, &t.mask, &im.glow[x.cur]]);
        cmd.dispatch_indirect(x.pl.get(self.shade), &p, &im.tiles, 0);
    }
    fn find(&self, cmd: &Cmd, x: &Ctx, im: &Images, p: Push) {
        let Some((lo, hi)) = self.seen.lo.zip(self.seen.hi) else { return };
        cmd.barrier();
        cmd.upload(&im.tiles, 0, &[0u32, 1, 1, 0]);
        cmd.barrier();
        cmd.storage(&[&im.near]);
        cmd.dispatch_px(x.pl.get(self.find), &Push { lo, hi, ..p }, x.t.res[0], x.t.res[1]);
        cmd.barrier();
    }

    fn set(&self, x: &Ctx, im: &Images, water: Option<&Image>, fog: Option<&Fog>) -> Set {
        let (t, cur, old, g) = (x.t, x.cur, x.old, x.t.read(x.cur));
        Set {
            depth: t.depth[cur].tex,
            normal: g.normal,
            albedo: g.albedo,
            material: g.material,
            motion_out: t.motion.rw[0],
            hdr_out: t.hdr[cur].rw[0],
            back: im.back.tex,
            back_mips: im.back.mips,
            near_out: im.near.rw[0],
            near: im.near.tex,
            water: water.map_or(u32::MAX, |w| w.tex),
            fog: fog.map_or(0, |f| f.sum().tex),
            prev_hdr: t.hdr[old].tex,
            prev_depth: t.depth[old].tex,
            mask_out: im.mask.rw[0],
            tint_out: im.tint[cur].rw[0],
            tint_old: im.tint[old].tex,
            motion: t.motion.tex,
            sun: g.sun,
            react_out: t.mask.rw[0],
            glow_out: im.glow[cur].rw[0],
            glow_old: im.glow[old].tex,
            tiles: im.tiles.addr,
            grid: self.grid,
        }
    }
}
