//! Figuren verformen: ihre Ecken aus Knochen, Stoff und Formzielen berechnen.
mod need;

use super::Ctx;
use crate::res::Resources;
use bytemuck::{Pod, Zeroable};
pub use need::place;
use skald_gpu::{Cmd, Pipe, Pipelines};
use std::collections::BTreeMap;

/// Platz und Aufwand einer Figur in diesem Bild
pub struct Skin {
    pub at: u64,
    /// 0 = kein Platz mehr, sie fehlt in diesem Bild
    pub count: u32,
    /// Erlaubter Fehler am Anfang und am Ende des Übergangs, siehe `levels.rs`
    pub error: [f32; 2],
    pub near: bool,
    pub build: bool,
    /// Kann im Bild sein. Sonst sind nur die Ecken für das Raytracing berechnet, zeichnen darf man sie nicht.
    pub seen: bool,
    /// So weit (m) kann ihr Raytracing-Netz vom gezeichneten abstehen, 0 = nicht der Rede wert
    pub lift: f32,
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
        let (dt, wind) = (x.last.passed(x.v), x.v.env.wind);
        // Dieselbe Richtung wie bei Pflanzen und Schnee
        let fur = Fur { wind: [0.9 * wind, 0.0, 0.4 * wind], now: x.v.time, before: x.v.time - dt, dt };
        let mut blows = 0;
        for (&s, p) in skins {
            let k = &res.skinned[s as usize];
            let m = &res.meshes[k.mesh as usize];
            if m.blows && blows == 0 {
                blows = cmd.data(&[fur]);
            }
            // Wer stillhält oder fern ist und in diesem Bild keine neue Haltung bekam, stand im vorigen genauso da
            let bones = cmd.data(&k.bones);
            let push = SkinPush {
                src: m.gpu.verts,
                skin: m.skin,
                bones,
                prev: if k.prev == k.bones { bones } else { cmd.data(&k.prev) },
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
            let bones = cmd.data(&c.bones);
            let still = k.fresh || c.prev.len() != c.bones.len() || c.prev == c.bones;
            let push = DrapePush {
                src: res.meshes[k.mesh as usize].gpu.verts,
                threads: c.threads.addr,
                bones,
                prev: if still { bones } else { cmd.data(&c.prev) },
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
