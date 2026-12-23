//! Figuren verformen: für jede entscheiden, wie genau sie sein muss, und ihre Ecken berechnen.
use super::{Ctx, Turn, eye::Eye};
use crate::{
    Instance,
    res::{POOL, Resources},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_asset::Mesh;
use skald_gpu::{Cmd, Pipe, Pipelines};
use std::collections::BTreeMap;

/// Platz und Aufwand einer Figur in diesem Bild
pub struct Skin {
    pub at: u64,
    pub count: u32,
    /// Erlaubter Fehler am Anfang und am Ende des Übergangs, siehe `levels.rs`
    pub error: [f32; 2],
    pub near: bool,
    pub build: bool,
    /// Kann im Bild sein. Sonst sind nur die Ecken für das Raytracing berechnet, zeichnen darf man sie nicht.
    pub seen: bool,
}
/// Nummer der Figur → ihr Platz in diesem Bild
pub type Skins = BTreeMap<u32, Skin>;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkinPush {
    src: u64,
    skin: u64,
    bones: u64,
    prev: u64,
    dst: u64,
    fur: u64,
    face: u64,
    count: u32,
    first: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct DrapePush {
    src: u64,
    threads: u64,
    bones: u64,
    prev: u64,
    torn: u64,
    dst: u64,
    count: u32,
    pad: u32,
}

/// Gegenstück zu `Fur` in skin.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Fur {
    wind: [f32; 3],
    now: f32,
    before: f32,
    dt: f32,
}

pub struct Figures {
    pipe: Pipe,
    cloth: Pipe,
    morph: Pipe,
}

/// Ein Formziel, siehe shaders/morph.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MorphPush {
    data: u64,
    sum: u64,
    reach: f32,
    weight: f32,
    count: u32,
    pad: u32,
}
impl Figures {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self {
            pipe: pl.compute("skin.slang", "skin"),
            cloth: pl.compute("cloth.slang", "drape"),
            morph: pl.compute("morph.slang", "morph"),
        }
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, res: &Resources, skins: &Skins) {
        self.faces(cmd, x, res, skins);
        let pool = res.pool.as_ref().map_or(0, |b| b.addr);
        let (dt, wind) = (x.v.dt.max(1e-4), x.v.env.wind);
        // Dieselbe Richtung wie bei Pflanzen und Schnee
        let fur = Fur { wind: [0.9 * wind, 0.0, 0.4 * wind], now: x.v.time, before: x.v.time - dt, dt };
        let mut blows = 0;
        for (&s, p) in skins {
            let k = &res.skinned[s as usize];
            let m = &res.meshes[k.mesh as usize];
            if m.blows && blows == 0 {
                blows = cmd.data(&[fur]);
            }
            let push = SkinPush {
                src: m.gpu.verts,
                skin: m.skin,
                bones: cmd.data(&k.bones),
                prev: cmd.data(&k.prev),
                dst: pool + p.at,
                fur: if m.blows { blows } else { 0 },
                face: k.face.as_ref().map_or(0, |f| f.at),
                count: p.count,
                first: k.fresh as u32,
            };
            cmd.dispatch(x.pl.get(self.pipe), &push, [p.count.div_ceil(64), 1, 1]);
        }
        cmd.barrier();
        self.drape(cmd, x, res, skins);
    }
    /// Ecken aus Stoff liegen auf ihrem Rechennetz statt an den Knochen
    fn drape(&self, cmd: &Cmd, x: &Ctx, res: &Resources, skins: &Skins) {
        let pool = res.pool.as_ref().map_or(0, |b| b.addr);
        let mut any = false;
        for (&s, p) in skins {
            let k = &res.skinned[s as usize];
            let Some(c) = &k.cloth else { continue };
            let count = if p.count >= res.meshes[k.mesh as usize].vertex_count { c.count } else { c.threads(p.count) };
            let push = DrapePush {
                src: res.meshes[k.mesh as usize].gpu.verts,
                threads: c.threads.addr,
                bones: cmd.data(&c.bones),
                prev: cmd.data(if k.fresh || c.prev.len() != c.bones.len() { &c.bones } else { &c.prev }),
                torn: if c.torn.is_empty() { 0 } else { cmd.data(&c.torn) },
                dst: pool + p.at,
                count,
                pad: 0,
            };
            cmd.dispatch(x.pl.get(self.cloth), &push, [count.div_ceil(64), 1, 1]);
            any = true;
        }
        if any {
            cmd.barrier();
        }
    }
    /// Formziele aller nahen Gesichter summieren. Nur was sich bewegt, kostet etwas.
    fn faces(&self, cmd: &Cmd, x: &Ctx, res: &Resources, skins: &Skins) {
        let all = || {
            skins.keys().filter_map(|s| {
                let k = &res.skinned[*s as usize];
                let m = &res.meshes[k.mesh as usize];
                Some((k.face.as_ref().filter(|f| f.sum != 0)?, m, m.info.morph.as_ref()?))
            })
        };
        if all().next().is_none() {
            return;
        }
        all().for_each(|(f, _, info)| f.clear(cmd, info.slots));
        cmd.barrier();
        for (f, m, info) in all() {
            for (i, weight) in f.active(info) {
                let t = &info.targets[i];
                let data = m.morphs + t.first as u64 * 12;
                let push = MorphPush { data, sum: f.sum, reach: t.reach, weight, count: t.count, pad: 0 };
                cmd.dispatch(x.pl.get(self.morph), &push, [t.count.div_ceil(64), 1, 1]);
            }
        }
        cmd.barrier();
    }
}

/// Vor der Instanztabelle: jedem Gesicht seine Daten für dieses Bild geben. Auf große Entfernung ruht die Mimik.
pub fn faces(cmd: &Cmd, res: &mut Resources, skins: &Skins, n: u64) {
    for (s, p) in skins {
        let k = &mut res.skinned[*s as usize];
        if let Some(f) = &mut k.face {
            f.prepare(cmd, &res.meshes[k.mesh as usize], n, k.fresh, p.near || p.seen && p.error[1] < 0.004);
        }
    }
}

/// Nach dem Bau der Raytracing-Netze: Haltung merken, für Bewegung im nächsten Bild. `more`: Derselbe Augenblick wird
/// noch einmal gezeichnet
pub fn settle(res: &mut Resources, skins: &Skins, more: bool) {
    for (s, p) in skins.iter().filter(|(_, p)| p.build) {
        res.skinned[*s as usize].built[p.near as usize] = true;
    }
    if more {
        return;
    }
    for s in &mut res.skinned {
        s.prev.clone_from(&s.bones);
        if let Some(c) = &mut s.cloth {
            c.prev.clone_from(&c.bones);
        }
        s.fresh = false;
    }
}

/// Was eine Figur braucht, bevor der gemeinsame Speicher verteilt ist
struct Want {
    s: u32,
    error: [f32; 2],
    seen: bool,
    near: bool,
    build: bool,
}

/// Für jede Figur entscheiden, wie viele Ecken und welches Raytracing-Netz dieses Bild braucht.
/// Figuren in der Ferne kosten dadurch fast nichts, außerhalb des Bildes bewegt sich nur ihr Schatten.
pub fn place(res: &mut Resources, things: &[Instance], eye: &Eye, turn: Turn, n: u64) -> Result<Skins> {
    let mut all = wants(res, things, eye, n);
    for w in &mut all {
        let k = &mut res.skinned[w.s as usize];
        k.level = match turn {
            Turn::On if !k.fresh => k.level,
            Turn::Start if !k.fresh => [k.level[1], w.error[1]],
            _ => w.error,
        };
        w.error = k.level;
    }
    let out = share(res, &all);
    for (s, p) in &out {
        if p.near && res.skinned[*s as usize].near.is_none() {
            let b = res.gpu.dynamic_blas(&res.skin_geo(res.skinned[*s as usize].mesh, false, 0))?;
            res.skinned[*s as usize].near = Some(b);
        }
    }
    Ok(out)
}

/// Alle Figuren, die nächste zuerst
fn wants(res: &Resources, things: &[Instance], eye: &Eye, n: u64) -> Vec<Want> {
    let cam = eye.pos;
    let mut fine = 0;
    let mut who: Vec<_> =
        things.iter().filter_map(|i| Some((i.skinned?, i.spot(cam)?, i.lod_bias, !i.body.is_empty()))).collect();
    who.sort_by(|a, b| a.1.0.distance_squared(cam).total_cmp(&b.1.0.distance_squared(cam)));
    let mut all = vec![];
    for (s, (pos, scale), bias, free) in who {
        let k = &res.skinned[s as usize];
        let m = &res.meshes[k.mesh as usize];
        let size = (m.radius + m.center.length()) * scale * 1.3;
        let d = pos.distance(cam);
        let seen = eye.frustum[..4].iter().all(|p| Vec3::from_slice(p).dot(pos) + p[3] > -size);
        let near = d < 11.0 * scale.max(0.6) && fine < 6;
        fine += near as usize;
        // Kleinster Fehler, der von hier aus noch erlaubt ist: geometry.slang benutzt genau denselben Wert
        let mid = if free { pos } else { pos + Vec3::Y * (cam.y - pos.y).clamp(0.0, m.max.y * scale) };
        let error = (mid.distance(cam) - 0.35 * scale).max(0.15) / (scale * eye.lod_px * bias);
        // Unsichtbares und Fernes wirft Schatten, die nicht in jedem Bild neu sein müssen
        let every = if near {
            1
        } else if seen {
            (d / 18.0) as u64 + 1
        } else {
            (d / 9.0) as u64 + 2
        }
        .min(12);
        let build = k.fresh || !k.built[near as usize] || (n + s as u64) % every == 0;
        all.push(Want { s, error: [error; 2], seen, near, build });
    }
    all
}

/// Den gemeinsamen Speicher für verformte Ecken verteilen.
fn share(res: &Resources, all: &[Want]) -> Skins {
    let limit = POOL * 32;
    let verts = |w: &Want, more: f32| {
        let m = &res.meshes[res.skinned[w.s as usize].mesh as usize];
        let rt = m.rt_need[!w.near as usize];
        (if w.seen { Mesh::need(&m.info, w.error[0].min(w.error[1]) * more).max(rt) } else { rt }).min(m.vertex_count)
    };
    // Stehen zu viele Figuren direkt vor der Kamera, werden alle gemeinsam etwas gröber
    let total = |more: f32| all.iter().map(|w| (verts(w, more) as u64 * 32).next_multiple_of(256)).sum::<u64>();
    let mut more = 1.0;
    while more < 1e4 && total(more) > limit {
        more *= 1.2;
    }
    let mut out = BTreeMap::new();
    let mut at = 0u64;
    for w in all {
        let n = verts(w, more);
        let full = at + n as u64 * 32 > limit;
        if full {
            log::warn!("too many characters at once: at most {} million vertices fit into memory", POOL / 1_000_000);
        }
        let skin = Skin {
            at: if full { 0 } else { at },
            count: n,
            error: w.error.map(|e| e * more),
            near: w.near,
            build: w.build,
            seen: w.seen,
        };
        out.insert(w.s, skin);
        at = (at + n as u64 * 32).next_multiple_of(256);
    }
    out
}
