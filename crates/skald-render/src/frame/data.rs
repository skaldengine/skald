//! Die Rahmendaten: alles, was die Shader über dieses Bild wissen. Gegenstück: `Frame` in shaders/common.slang
use super::{T_WIND, all_savings, eye::Eye, tracks};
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
        eye.fill(&mut d, &self.last);
        self.levels.fill(&mut d);
        self.sizes(&mut d);
        self.scene(&mut d, cmd, v);
        sky(&mut d, &v.env, self.skies.get(&v.env.sky_image).copied());
        look(&mut d, v);
        let at = [eye.pos, d.sun_dir.into(), self.origin];
        let air = self.passes.weather.data(&v.air, (self.n & 1) as usize, at);
        d.air = cmd.data(&[air]);
        d.indirect = self.passes.indirect.data(cmd, v, eye.pos, self.n);
        d.contact = self.passes.contact.data(&v.env).map_or(0, |c| cmd.data(&[c]));
        d.time = v.time;
        d.dt = v.dt.max(1e-4);
        d.debug = v.debug;
        d.number = self.n as u32;
        d.reset = reset;
        d.origin = self.origin.into();
        d.reference = self.reference;
        // Wer für jeden Bildpunkt mehrere Strahlen bezahlt, will nicht am Glas sparen. Vergleichsbilder auch nicht
        let full = self.quality.samples > 1 || self.quality.reference || self.reference == 2;
        let off = self.tests | if full { all_savings() } else { 0 };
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
        (d.fire_first, d.fire_count) = self.fire_tex;
        let p = &self.passes;
        let l = p.lighting.lamps.now;
        (d.lights, d.lamps, d.light_count) = (l.lights, l.lamps, l.count);
        d.sky_tex = p.sky.img.tex;
        d.fog_tex = p.fog.sum().tex;
        d.trail_tex = p.tracks.now((self.n & 1) as usize).tex;
        d.trail_center = p.tracks.center.into();
        d.trail_size = tracks::SIZE;
        d.trail_depth = 1.0;
        p.rubber.fill(d, v);
        d.plan = p.plan.now;
        p.water.fill(d, cmd, v, (self.n & 1) as usize);
        p.decals.fill(d);
    }
}

/// Feuer, Schwaden und Tritte. Leere Listen bekommen einen Platzhalter, damit ihre Adresse gilt.
fn lists(d: &mut FrameGpu, cmd: &Cmd, v: &View, cam: Vec3) {
    // Fernes zuerst, damit sich Flammen richtig überdecken
    let mut fires = v.fires.clone();
    fires.retain(|f| f[3] > 0.0 && f[7] > 0.0);
    let far = |f: &[f32; 8]| Vec3::from_slice(&f[..3]).distance_squared(cam);
    fires.sort_by(|a, b| far(b).total_cmp(&far(a)));
    d.fires_n = fires.len() as u32;
    if fires.is_empty() {
        fires.push([0.0; 8]);
    }
    d.fires = cmd.data(&fires);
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
    if treads.is_empty() {
        treads.push(Tread::zeroed());
    }
    d.treads = cmd.data(&treads);
}

/// Sonne, Himmel, Nebel und Wetter. `photo`: Nummer und mittleres Licht des Himmelsbildes
fn sky(d: &mut FrameGpu, e: &Env, photo: Option<(u32, [f32; 3])>) {
    let (sa, sh) = (e.sun_angle.to_radians(), e.sun_height.to_radians());
    d.sun_dir = [sa.cos() * sh.cos(), sh.sin(), sa.sin() * sh.cos()];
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
    d.fog_color = e.horizon;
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
    d.see_through = c.see_through;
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
