//! Die Rahmendaten: alles, was die Shader über dieses Bild wissen. Gegenstück: `Frame` in shaders/common.slang
use super::{T_WIND, eye::Eye, indirect, tracks};
use crate::{Env, MistGpu, Quality, Renderer, Tread, View, gpu_types::FrameGpu};
use bytemuck::Zeroable;
use glam::Vec3;
use skald_gpu::Cmd;

impl Renderer {
    pub(super) fn data(&self, cmd: &Cmd, v: &View, eye: &Eye, instances: u64, reset: u32) -> FrameGpu {
        let mut d = FrameGpu::zeroed();
        d.instances = instances;
        d.instance_count = v.instances.len().min(crate::MAX_INST as usize) as u32;
        d.pages = cmd.data(&[self.res.stream.gpu()]);
        lists(&mut d, cmd, v, eye.pos);
        self.fires(&mut d, cmd, v, eye.pos);
        eye.fill(&mut d, &self.last);
        self.levels.fill(&mut d);
        self.sizes(&mut d);
        self.scene(&mut d, cmd, v);
        sky(&mut d, &v.env, self.skies.get(&v.env.sky_image).copied());
        look(&mut d, v);
        let at = [eye.pos, d.sun_dir.into(), self.origin];
        let mut air = self.passes.weather.data(&v.air, (self.n & 1) as usize, at);
        if self.passes.rays.is_none() {
            air.on = 0;
            (d.water_map, d.damp_map) = (u32::MAX, u32::MAX);
            d.indirect = indirect::without_rays(cmd, v, eye.pos);
        }
        d.air = cmd.data(&[air]);
        if let Some(r) = &self.passes.rays {
            d.indirect = r.indirect.data(cmd, v, eye.pos, self.n);
            d.contact = r.contact.data(&v.env).map_or(0, |c| cmd.data(&[c]));
        }
        d.time = v.time;
        d.dt = self.last.passed(v);
        d.debug = v.debug;
        d.number = self.n as u32;
        d.reset = reset;
        d.origin = self.origin.into();
        d.reference = self.reference;
        let off = self.off();
        (d.tests, d.tests_b) = (off as u32, (off >> 32) as u32);
        if self.tests & T_WIND != 0 {
            d.wind = 0.0;
        }
        quality(&mut d, &self.quality);
        d
    }

    fn sizes(&self, d: &mut FrameGpu) {
        let Some(t) = &self.t else { return };
        let (rw, rh) = (t.res[0] as f32, t.res[1] as f32);
        d.res = [rw, rh];
        d.res_inv = [1.0 / rw, 1.0 / rh];
        d.out_res = [t.out[0] as f32, t.out[1] as f32];
        d.mip_bias = (rw / t.out[0] as f32).log2() - 0.25;
    }

    /// Tabellen und Bilder, die über das einzelne Bild hinaus leben
    fn scene(&self, d: &mut FrameGpu, cmd: &Cmd, v: &View) {
        d.meshes = self.res.mesh_buf.as_ref().map_or(0, |b| b.addr);
        d.materials = self.res.material_buf.as_ref().map_or(0, |b| b.addr);
        let pick = |n: &str| self.res.sets.get(n).map_or([0; 3], |s| s.ids);
        [d.snow_base, d.snow_norm, d.snow_orm] = pick("snow_fresh");
        [d.packed_base, d.packed_norm, d.packed_orm] = pick("snow_packed");
        [d.moss_base, d.moss_norm, d.moss_orm] = pick("moss");
        d.blue_noise = self.blue_noise;
        (d.fire_first, d.fire_count) = self.fire_tex.map_or((0, 0), |t| (t.first, t.frames));
        let p = &self.passes;
        let l = p.lamps.now;
        (d.lights, d.lamps, d.light_count) = (l.lights, l.lamps, l.count);
        d.sky_tex = p.sky.img.tex;
        d.fog_tex = p.fog.sum().tex;
        let map = &p.tracks.map;
        (d.trail_tex, d.trail_at, d.trail_center) = (p.tracks.img.tex, map.corner(), map.center.into());
        d.trail_size = if map.blank || p.rays.is_none() { 0.0 } else { tracks::SIZE };
        p.rubber.fill(d, v);
        d.plan = p.plan.now;
        p.water.fill(d, cmd, v, (self.n & 1) as usize);
        p.decals.fill(d);
    }
}

/// Schwaden und Tritte. Leere Listen bekommen einen Platzhalter, damit ihre Adresse gilt.
fn lists(d: &mut FrameGpu, cmd: &Cmd, v: &View, cam: Vec3) {
    let mut mists = v.mists.clone();
    mists.truncate(32);
    d.mists_n = mists.len() as u32;
    if mists.is_empty() {
        mists.push(MistGpu::zeroed());
    }
    d.mists = cmd.data(&mists);
    let mut treads = v.treads.clone();
    let far = |t: &Tread| Vec3::from(t.pos).distance_squared(cam);
    treads.sort_by(|a, b| far(a).total_cmp(&far(b)));
    treads.truncate(8);
    d.treads_n = treads.len() as u32;
    treads.push(around(&treads, v.dt));
    d.treads = cmd.data(&treads);
}
/// Ein Kreis um alle Tritte, hinter dem letzten: Wer draußen steht, muss keinen einzelnen fragen. Weit genug auch für
/// das vorige Bild
fn around(all: &[Tread], dt: f32) -> Tread {
    let at = all.iter().map(|t| Vec3::from(t.pos)).sum::<Vec3>() / all.len().max(1) as f32;
    let reach =
        |t: &Tread| (Vec3::from(t.pos) - at).with_y(0.0).length() + t.radius + Vec3::from(t.vel).length() * dt + 0.01;
    Tread { pos: at.into(), radius: all.iter().map(reach).fold(0.0, f32::max), ..Tread::zeroed() }
}

/// Sonne, Himmel, Nebel und Wetter. `photo`: Nummer und mittleres Licht des Himmelsbildes
fn sky(d: &mut FrameGpu, e: &Env, photo: Option<(u32, [f32; 3])>) {
    d.sun_dir = e.sun_dir().into();
    d.sun_radius = (e.sun_size * 0.5).to_radians().tan();
    d.sun_color = (Vec3::from(e.sun_color) * e.sun_strength).into();
    d.moon = e.moon as u32;
    // Nordlicht gibt es nur vor dunklem Himmel, am Tag stünde es als türkiser Fleck zwischen den Wolken
    let bright = Vec3::from(e.zenith).dot(Vec3::new(0.2126, 0.7152, 0.0722));
    d.aurora = e.aurora * ((0.10 - bright) / 0.035).clamp(0.0, 1.0);
    // Umgebungslicht: Mittel des Himmels, für Partikel, Nebel und letzte Abpraller
    let ambient = (Vec3::from(e.zenith) * 0.55 + Vec3::from(e.horizon) * 0.45) * e.sky
        + Vec3::new(0.02, 0.10, 0.06) * d.aurora * 0.12;
    d.ambient = photo.map_or(ambient, |p| Vec3::from(p.1) * e.sky).into();
    (d.sky_zenith, d.sky_horizon) = photo.map_or((e.zenith, e.horizon), |p| (p.1, p.1));
    d.sky_intensity = e.sky;
    d.sky_img = photo.map_or(u32::MAX, |p| p.0);
    d.sky_turn = e.sky_turn / 360.0;
    d.cloud = e.clouds;
    (d.fog_color, d.fog_own) = (e.fog_color, e.fog_own.clamp(0.0, 1.0));
    d.sun_disc = e.sun_disc.max(0.0);
    d.sky_look = e.sky_look.max(0.0);
    d.fog_sky = e.fog_sky.clamp(0.0, 1.0);
    d.fog_fade = e.fog_fade.max(0.0);
    d.fog_back = e.fog_back.clamp(0.0, 1.0);
    d.fog_density = e.fog;
    // Bei 0 stünde im Nebel 0 durch 0
    d.fog_height = e.fog_height.max(0.1);
    d.fog_far = e.fog_far.max(5.0);
    d.wind = e.wind;
    d.snowfall = e.snowfall;
}

/// Was der Spieler sich leistet
fn quality(d: &mut FrameGpu, q: &Quality) {
    let traced = |r: crate::Rays| if q.gi { r.stride() } else { 0 };
    d.rays = [q.shadows.stride().max(1), traced(q.indirect), traced(q.reflections), q.samples.clamp(1, 4)];
    d.reach = [q.indirect_reach, q.reflection_reach, q.reflection_rough, 0.0];
    (d.hit_shadows, d.bounces) = (q.hit_shadows as u32, q.bounces);
    d.water = (q.water as u32).max(1);
}

/// Kamera als Gerät und die Entwicklung des Bildes
fn look(d: &mut FrameGpu, v: &View) {
    let (c, e) = (&v.cam, &v.env);
    (d.see_through, d.see_plants) = (c.see_through, c.see_plants);
    d.focus = c.focus;
    d.aperture = c.aperture;
    d.squeeze = c.lens.squeeze.max(1.0);
    d.exposure = e.exposure;
    d.grade_lift = e.lift;
    d.saturation = e.saturation;
    d.contrast = e.contrast;
    d.vignette = e.vignette;
    d.fade = v.fade;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_circle_around_all_treads_holds_each_of_them_now_and_a_frame_ago() {
        let t = |x: f32, z: f32, radius, vel| Tread { pos: [x, x, z], radius, vel, ..Tread::zeroed() };
        let all = [t(0.0, 0.0, 0.5, [0.0; 3]), t(4.0, 1.0, 0.3, [9.0, 0.0, 0.0]), t(-2.0, 7.0, 2.0, [0.0, 0.0, -3.0])];
        let (c, dt) = (around(&all, 0.1), 0.1);
        for a in &all {
            for back in [0.0, dt] {
                let d = Vec3::from(a.pos) - Vec3::from(a.vel) * back - Vec3::from(c.pos);
                assert!(d.with_y(0.0).length() + a.radius <= c.radius, "{:?}", a.pos);
            }
        }
        assert_eq!(around(&[], dt).radius, 0.0);
    }
}
