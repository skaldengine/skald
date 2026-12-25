//! Flammen eines Bildes, jede mit ihrer Aufnahme. Gezeichnet werden sie in shaders/composite_fire.slang
use crate::{
    FireView, Renderer, View, VolumeTex,
    gpu_types::{FireGpu, FrameGpu},
};
use glam::Vec3;
use skald_gpu::Cmd;

impl FireGpu {
    fn of(f: &FireView, t: &VolumeTex) -> Self {
        // Schräg ist sie so lang wie aufrecht, also weniger hoch
        let low = 1.0 / (1.0 + f.lean[0].powi(2) + f.lean[1].powi(2)).sqrt();
        let by = Vec3::new(f.stretch[0], f.stretch[1] * low, f.stretch[0]) * f.scale;
        Self {
            lo: (f.pos + Vec3::from(t.lo) * by).into(),
            heat: f.heat,
            size: (Vec3::from(t.size) * by).into(),
            taper: f.taper,
            tint: f.tint,
            scale: f.scale,
            first: t.first,
            count: t.frames,
            gas: t.gas as u32,
            pace: t.pace,
            rise: t.rise / (t.pace * t.size[1]),
            lean: f.lean,
            foot: f.pos.y,
        }
    }
}
impl Renderer {
    /// Fernes zuerst, damit sich Flammen richtig überdecken
    pub(super) fn fires(&self, d: &mut FrameGpu, cmd: &Cmd, v: &View, cam: Vec3) {
        let mut all: Vec<_> = v.fires.iter().filter(|f| f.scale > 0.0 && f.heat > 0.0).collect();
        all.sort_by(|a, b| b.pos.distance_squared(cam).total_cmp(&a.pos.distance_squared(cam)));
        let of = |f: &FireView| match f.volume.as_str() {
            "" => self.fire_tex,
            n => self.res.volumes.get(n).copied(),
        };
        let mut out: Vec<_> = all.into_iter().filter_map(|f| Some(FireGpu::of(f, &of(f)?))).collect();
        d.fires_n = out.len() as u32;
        if out.is_empty() {
            // Damit die Adresse gilt
            out.push(FireGpu::default());
        }
        d.fires = cmd.data(&out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flame_stretches_around_its_foot() {
        let t = VolumeTex {
            first: 7,
            frames: 48,
            wide: 0.5,
            lo: [-0.25, 0.0, -0.25],
            size: [0.5, 1.0, 0.5],
            pace: 20.0,
            rise: 1.0,
            gas: true,
        };
        let f = FireView {
            pos: Vec3::new(1.0, 2.0, 3.0),
            scale: 2.0,
            heat: 1.0,
            stretch: [3.0, 0.5],
            taper: 0.0,
            lean: [0.0; 2],
            tint: [1.0; 3],
            volume: String::new(),
        };
        let g = FireGpu::of(&f, &t);
        assert_eq!((g.lo, g.size), ([-0.5, 2.0, 1.5], [3.0, 1.0, 3.0]));
        // Ein Bild weiter ist das Heiße ein Zwanzigstel der Höhe gestiegen
        assert_eq!((g.rise, g.first, g.gas), (0.05, 7, 1));
        // Vom Wind umgelegt behält sie ihre Länge
        let g = FireGpu::of(&FireView { lean: [0.75, 0.0], ..f }, &t);
        assert_eq!((g.size, g.lean, g.foot), ([3.0, 0.8, 3.0], [0.75, 0.0], 2.0));
    }
}
