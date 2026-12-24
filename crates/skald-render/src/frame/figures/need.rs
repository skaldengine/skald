//! Wie genau jede Figur in diesem Bild sein muss, und ihr Platz im gemeinsamen Speicher.
use super::{Skin, Skins, faces};
use crate::{
    Instance,
    frame::{Turn, eye::Eye},
    res::Resources,
};
use anyhow::Result;
use glam::Vec3;
use skald_asset::Mesh;
use skald_gpu::Cmd;
use skald_work::{gather, part};
use std::collections::{BTreeMap, BTreeSet};

/// Was eine Figur braucht, bevor der gemeinsame Speicher verteilt ist
struct Want {
    s: u32,
    error: [f32; 2],
    seen: bool,
    near: bool,
    build: bool,
    /// Siehe [`Skin::lift`], ohne den Fehler des Gezeichneten
    lift: f32,
    /// Größe in der Welt je Meter im Modell, und so weit darf ein Strahl höchstens angehoben werden
    scale: f32,
    most: f32,
}

/// Für jede Figur entscheiden, wie viele Ecken und welches Raytracing-Netz dieses Bild braucht.
/// Figuren in der Ferne kosten dadurch fast nichts, außerhalb des Bildes bewegt sich nur ihr Schatten.
/// `hairy`: Auf ihnen wachsen Haare, sie brauchen immer das nahe Netz dafür
pub fn place(
    cmd: &Cmd,
    res: &mut Resources,
    things: &[Instance],
    (eye, turn): (&Eye, Turn),
    hairy: &BTreeSet<u32>,
    n: u64,
) -> Result<Skins> {
    part!("figures");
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
    let out = share(res, &all, hairy);
    for (s, p) in &out {
        if p.near && res.skinned[*s as usize].near.is_none() {
            let b = res.gpu.dynamic_blas(&res.skin_geo(res.skinned[*s as usize].mesh, false, 0))?;
            res.skinned[*s as usize].near = Some(b);
        }
    }
    faces(cmd, res, &out, n);
    Ok(out)
}

/// So weit hebt ein Strahl bei einer nahen Figur ab, deren Netz für die Strahlen um `off` Meter danebenliegt. Was auf Haut
/// ohnehin geschieht (siehe rt_face.slang), braucht nichts. Mehr als 5 mm nähmen Falten ihren Schatten
fn close(off: f32) -> f32 {
    if off > 0.0012 { off.min(0.005) } else { 0.0 }
}

/// Alle Figuren, die nächste zuerst
fn wants(res: &Resources, things: &[Instance], eye: &Eye, n: u64) -> Vec<Want> {
    let cam = eye.pos;
    let mut fine = 0;
    // Unter tausenden Dingen sind wenige Figuren, danach suchen alle Kerne
    let mut who: Vec<_> = gather(things.len(), 1024, |r, out| {
        out.extend(things[r].iter().filter_map(|i| Some((i.skinned?, i.spot(cam)?, i.lod_bias, !i.body.is_empty()))));
    });
    who.sort_by(|a, b| a.1.0.distance_squared(cam).total_cmp(&b.1.0.distance_squared(cam)));
    let mut all = vec![];
    let mut new = 0;
    for (s, (pos, scale), bias, free) in who {
        let k = &res.skinned[s as usize];
        let m = &res.meshes[k.mesh as usize];
        let size = (m.radius + m.center.length()) * scale * 1.3;
        let d = pos.distance(cam);
        let seen = eye.frustum[..4].iter().all(|p| Vec3::from_slice(p).dot(pos) + p[3] > -size);
        // Das genaue Netz einer Figur entsteht, wenn sie das erste Mal nahe ist. Kommen mehrere zugleich, eines je Bild,
        // sonst stockt es. Wer gerade erst auftaucht, hat noch keines, das so lange reichte
        let have = k.near.is_some() || k.fresh || new == 0;
        let near = d < 11.0 * scale.max(0.6) && fine < 6 && have;
        new += (near && k.near.is_none()) as usize;
        fine += near as usize;
        // Kleinster Fehler, der von hier aus noch erlaubt ist: geometry.slang benutzt genau denselben Wert
        // Kein `clamp`: Liegt eine Figur ganz unter ihrem Ursprung, ist die obere Grenze negativ
        let mid = if free { pos } else { pos + Vec3::Y * (cam.y - pos.y).max(0.0).min(m.max.y * scale) };
        let error = (mid.distance(cam) - 0.35 * scale).max(0.15) / (scale * eye.lod_px * bias);
        // Unsichtbares und Fernes wirft Schatten, die nicht in jedem Bild neu sein müssen. Große Tiere holen weit aus:
        // Ihre Flügel lägen sonst Meter neben dem Netz, das die Strahlen treffen
        let big = (m.radius * scale).max(1.0);
        let every = if near {
            1
        } else if seen {
            (d / (18.0 * big)) as u64 + 1
        } else {
            (d / (9.0 * big)) as u64 + 2
        }
        .min(12);
        let build = k.fresh || !k.built[near as usize] || (n + s as u64) % every == 0;
        // Das ferne Netz ist gröber und steht noch in der Haltung von vor ein paar Bildern
        let late = 0.03 * big * (every - 1) as f32;
        let lift = if near { close(m.info.rt_error * scale) } else { Mesh::far_error(&m.info) * scale + late };
        let most = 0.2 * m.radius * scale;
        all.push(Want { s, error: [error; 2], seen, near, build, lift, scale, most });
    }
    all
}

/// Den gemeinsamen Speicher für verformte Ecken verteilen.
fn share(res: &mut Resources, all: &[Want], hairy: &BTreeSet<u32>) -> Skins {
    let verts = |res: &Resources, w: &Want, more: f32| {
        let m = &res.meshes[res.skinned[w.s as usize].mesh as usize];
        let hair = if w.seen && hairy.contains(&w.s) { m.turf_need() } else { 0 };
        let rt = m.rt_need[!w.near as usize].max(hair);
        (if w.seen { Mesh::need(&m.info, w.error[0].min(w.error[1]) * more).max(rt) } else { rt }).min(m.vertex_count)
    };
    // Stehen zu viele Figuren direkt vor der Kamera, werden alle gemeinsam etwas gröber
    let sum = |res: &Resources, more: f32| {
        all.iter().map(|w| (verts(res, w, more) as u64 * 32).next_multiple_of(256)).sum::<u64>()
    };
    let need = sum(res, 1.0);
    let limit = res.skin_room(need);
    let res = &*res;
    let total = |more: f32| sum(res, more);
    let mut more = 1.0;
    while more < 1e4 && total(more) > limit {
        more *= 1.2;
    }
    let mut out = BTreeMap::new();
    let (mut at, mut full) = (0u64, false);
    for w in all {
        let mut n = verts(res, w, more);
        full |= at + n as u64 * 32 > limit;
        if full {
            // Die fernsten bleiben weg. Auf dem Platz der ersten zerrissen sie die Figur direkt vor der Kamera
            n = 0;
        }
        // Auch das Gezeichnete weicht ab, im Mittel um die Hälfte des Erlaubten
        let drawn = 0.5 * w.error[0].max(w.error[1]) * more * w.scale;
        let skin = Skin {
            at: if full { 0 } else { at },
            count: n,
            error: w.error.map(|e| e * more),
            near: w.near,
            build: w.build && !full,
            seen: w.seen && !full,
            lift: if w.near { w.lift } else { (w.lift + drawn).min(w.most) },
        };
        out.insert(w.s, skin);
        at = (at + n as u64 * 32).next_multiple_of(256);
    }
    if full {
        log::warn!("too many characters at once: at most {} thousand vertices fit into memory", limit / 32_000);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::close;

    #[test]
    fn rays_leave_a_close_figure_by_as_much_as_its_mesh_is_off() {
        assert_eq!(close(0.0005), 0.0, "skin is lifted by more than that anyway");
        assert_eq!(close(0.003), 0.003);
        assert_eq!(close(0.013), 0.005, "folds keep their shadows");
    }
}
