//! Weitere Wirbel und Verdrehknochen: Ohne sie knickt der Rücken an einer Stelle, und der Unterarm wird am Handgelenk
//! zum Bonbonpapier.
use super::{Helper, Way};
use crate::anim::rig::Rig;
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// Drehung von `q` um `axis`, −π..π
pub(in crate::anim) fn angle(q: Quat, axis: Vec3) -> f32 {
    let a = 2.0 * Vec3::new(q.x, q.y, q.z).dot(axis).atan2(q.w);
    let a = if a > PI {
        a - TAU
    } else if a < -PI {
        a + TAU
    } else {
        a
    };
    // Weiter dreht sich kein Glied. Dahinter wäre auch nicht klar, in welche Richtung
    a.clamp(-1.9, 1.9)
}
/// Alle Knochen über `b`, der nächste zuerst
pub(super) fn above(r: &Rig, b: usize) -> impl Iterator<Item = usize> + '_ {
    std::iter::successors(usize::try_from(r.parent[b]).ok(), |p| usize::try_from(r.parent[*p]).ok())
}
pub(super) fn find(r: &Rig) -> Vec<Helper> {
    let loose = |b: usize| r.loose.binary_search(&b).is_ok();
    let mut out = vec![];
    for w in r.spine.windows(2) {
        let mut path: Vec<usize> = above(r, w[1]).take_while(|b| *b != w[0]).collect();
        // Hängen die beiden gar nicht aneinander?
        if path.last().is_some_and(|b| r.parent[*b] < 0) {
            continue;
        }
        path.reverse();
        let n = path.len() as f32 + 1.0;
        let bones = path.into_iter().enumerate().filter(|(_, b)| loose(*b));
        out.extend(
            bones.map(|(k, bone)| Helper { bone, way: Way::Between { a: w[0], b: w[1], t: (k + 1) as f32 / n } }),
        );
    }
    for &bone in &r.loose {
        let Some(limb) = above(r, bone).find(|b| !loose(*b)) else { continue };
        out.extend(in_limb(r, bone, limb).map(|way| Helper { bone, way }));
    }
    out
}
/// Liegt der Knochen in einem Arm oder Bein auf der Achse des Gliedes `limb`, oder heißt er nach seiner Aufgabe?
fn in_limb(r: &Rig, bone: usize, limb: usize) -> Option<Way> {
    let all = (0..2).flat_map(|k| [(&r.arm[k], r.clav[k]), (&r.leg[k], r.spine[0])]);
    let (l, up) = all.into_iter().find(|(l, _)| l.a == limb || l.b == limb)?;
    let upper = l.a == limb;
    let end = if upper { l.b } else { l.c };
    let (d, on) = (r.bind[end] - r.bind[limb], r.bind[bone] - r.bind[limb]);
    let (long, axis) = (d.length(), d.normalize_or_zero());
    if long < 1e-4 {
        return None;
    }
    let t = on.dot(axis) / long;
    let aside = (on - axis * (t * long)).length() / long;
    let named = ["twist", "roll"].iter().any(|w| r.names[bone].contains(w)) && (-0.15..1.1).contains(&t);
    if !named && !(aside < 0.04 && (0.1..0.95).contains(&t)) {
        return None;
    }
    let t = t.clamp(0.0, 1.0);
    Some(if upper {
        Way::Against { limb, up, axis, t: 1.0 - t }
    } else {
        // Sitzt er am Ellenbogen, bewegt er trotzdem die Haut vor dem Handgelenk
        Way::Along { limb, end, axis, t: if t < 0.15 { 0.5 } else { t } }
    })
}
