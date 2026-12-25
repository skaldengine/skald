//! Ein Bild einer 2D-Szene. Eigener Ablauf mit eigenen Bildern: Von den Schritten für 3D läuft keiner, und keins ihrer
//! Zwischenbilder belegt Speicher.
pub(super) mod art;
mod finish;
mod glow;
mod light;
mod paint;
mod targets;

use super::{snap::Snap, ui::Ui};
use crate::{FlatView, Look, Part, View};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Gpu, HdrSpace, Image, ImageDesc, Pipelines};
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
    /// Punkt des Rasters der Welt an der linken oberen Ecke
    origin: [f32; 2],
    halo: [f32; 2],
    /// Nur für [`glow`]: So weit rückt alles auf dessen Raster
    nudge: [f32; 2],
    slide: [f32; 2],
}
const NONE: u32 = u32::MAX;

/// Was nicht zur Szene gehört: Schrift, Nummer des Bildes, Geschmack des Spielers, Farbraum des Bildschirms
pub struct Set<'a> {
    pub font: u32,
    /// Siehe [`super::ui::alone`]
    pub ui: u64,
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
    /// Je Ansicht eines geteilten Bildschirms eigene, sonst nur die ersten
    t: Vec<Targets>,
    /// Alle Ansichten zusammen, ohne Teilung liegt hier nichts
    whole: Option<Image>,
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
            t: vec![],
            whole: None,
        })
    }
    /// Das fertige Bild
    pub fn picture(&self) -> Option<&Image> {
        self.whole.as_ref().or(self.t.first().map(|t| &t.ldr))
    }
    /// Ist das Bild für einen HDR-Bildschirm?
    pub fn wide(&self) -> bool {
        self.t.first().is_some_and(|t| t.want.wide)
    }
    /// Größe, in der die Bilder gezeichnet werden
    pub fn size(&self) -> [u32; 2] {
        self.t.first().map_or([0; 2], |t| t.size)
    }
    /// Zwischenbilder und alle Bilder der Szene freigeben, wenn das Spiel wieder in 3D weitergeht
    pub fn rest(&mut self) {
        self.t.clear();
        self.art = Default::default();
        self.whole = None;
    }
    /// Alle Ansichten desselben Augenblicks, danach einmal die Anzeigen darüber
    pub fn record(
        &mut self,
        cmd: &mut Cmd,
        pl: &mut Pipelines,
        (views, parts): (&[View], &[Part]),
        out: [u32; 2],
        s: &Set,
    ) -> Result<()> {
        let wide = s.hdr.is_some();
        self.t.truncate(views.len());
        self.join(&cmd.gpu, (views.len() > 1).then_some(out), wide)?;
        for (k, v) in views.iter().enumerate() {
            let Some(w) = &v.flat else { continue };
            if k > 0 {
                // Die Schatten der Lampen liegen für alle Ansichten im selben Speicher
                cmd.barrier();
            }
            self.scene(cmd, pl, k, (v, w), parts.get(k).map_or(out, |p| p.size), s)?;
            if let (Some(p), Some(whole)) = (parts.get(k), &self.whole) {
                cmd.blit_to(&self.t[k].ldr, whole, p.at, p.size, p.flip);
            }
        }
        let first = self.t.first().map(|t| &t.ldr);
        let (Some(v), Some(on)) = (views.first(), self.whole.as_ref().or(first)) else { return Ok(()) };
        self.snap.record(cmd, on, s.n)?;
        cmd.scope("ui", |cmd| {
            self.ui.renew(cmd, v)?;
            self.ui.over(cmd, pl, v, (s.font, s.ui), on, wide);
            self.finish.display(cmd, pl, s, on);
            anyhow::Ok(())
        })
    }
    /// Das Bild, in dem alle Ansichten zusammenkommen, in der Größe `out` oder keins
    fn join(&mut self, gpu: &Gpu, out: Option<[u32; 2]>, wide: bool) -> Result<()> {
        let Some(out) = out else {
            self.whole = None;
            return Ok(());
        };
        let format = targets::picture(wide);
        if self.whole.as_ref().is_none_or(|w| [w.w(), w.h()] != out || w.format != format) {
            let d = ImageDesc::d2("split screen", format, out[0], out[1]).storage().color();
            self.whole = Some(gpu.image(&d)?);
        }
        Ok(())
    }
    /// Was die Kamera der Ansicht `k` sieht, ohne Anzeigen
    fn scene(
        &mut self,
        cmd: &mut Cmd,
        pl: &mut Pipelines,
        k: usize,
        (v, w): (&View, &FlatView),
        out: [u32; 2],
        s: &Set,
    ) -> Result<()> {
        let want = targets::Want::new(w, out, s.hdr.is_some());
        match self.t.get_mut(k) {
            Some(t) if t.want == want => {}
            Some(t) => *t = Targets::new(&cmd.gpu, want)?,
            None => self.t.push(Targets::new(&cmd.gpu, want)?),
        }
        let ids = cmd.scope("pictures", |cmd| self.art.fetch(cmd, &w.art, s.n))?;
        let whole = data(v, w, &self.t[k]);
        let f = cmd.data(&[whole]);
        if self.paint.needs_behind(&Ctx { s, v, w, t: &self.t[k], pl, f }) {
            self.t[k].need_behind(&cmd.gpu)?;
        }
        let x = Ctx { s, v, w, t: &self.t[k], pl, f };
        let lists = self.paint.lists(cmd, &x, &ids);
        if w.lit {
            cmd.scope("light", |cmd| self.light.record(cmd, &x));
            if w.bounce > 0.0 {
                let x = Ctx { f: cmd.data(&[on_grid(whole, w)]), ..x };
                cmd.scope("glow", |cmd| self.glow.record(cmd, &x, &self.paint, &lists));
            }
        }
        cmd.scope("sprites", |cmd| self.paint.record(cmd, &x, &lists));
        cmd.scope("post", |cmd| self.finish.record(cmd, &x));
        Ok(())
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
        origin: [w.at[0] * w.fit.texels - size[0] * 0.5, -w.at[1] * w.fit.texels - size[1] * 0.5],
        halo: [t.halo.emit.w() as f32, t.halo.emit.h() as f32],
        nudge: [0.0; 2],
        slide: [0.0; 2],
    }
}
/// Das Bild des Leuchtenden ist grob. Sein Raster liegt fest in der Welt: Zöge es mit der Kamera, träfe es Kleines mal
/// mit mehr und mal mit weniger Punkten, und dessen Licht flackerte
fn on_grid(f: FlatGpu, w: &FlatView) -> FlatGpu {
    let cell = [0, 1].map(|i| 2.0 * f.half[i] / f.halo[i]);
    // Die linke obere Ecke in Punkten dieses Rasters, höchstens einen halben daneben
    let corner = [(w.at[0] - f.half[0]) / cell[0], (w.at[1] + f.half[1]) / cell[1]];
    let off = corner.map(|c| c - c.round());
    FlatGpu { nudge: [off[0] * cell[0], off[1] * cell[1]], slide: [-off[0] / f.halo[0], off[1] / f.halo[1]], ..f }
}
