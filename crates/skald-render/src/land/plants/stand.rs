//! Pflanzen eines Stücks als Dinge im Bild: Größe, Farbe und wie genau sie gezeichnet werden.
use super::{Shown, cell::Sown};
use crate::view::{I_WIND, Instance, Plan};
use glam::{Mat4, Vec3, Vec3Swizzles};
use skald_land::{Flora, desc::PlantDesc};

/// Weiter weg stehen kleine Pflanzen dünner
pub(super) fn thin(d: f32) -> f32 {
    (1.35 - d * 1.2).min(1.0)
}
/// Netze einer Art, soweit sie da sind, und ob sie ausgeschnittene Blätter haben
pub(super) type Models = Vec<Option<(u32, bool)>>;
/// Pflanzen eines Stücks als Dinge im Bild
pub(super) struct Stand<'a> {
    pub flora: &'a Flora,
    pub models: &'a [Models],
    pub grass: bool,
    pub limit: f32,
    pub eye: Vec3,
    pub s: &'a Shown<'a>,
    /// Straßen und Häuser, auf denen nichts wächst
    pub plan: Option<&'a Plan>,
}
impl Stand<'_> {
    pub fn put(&self, all: &[Sown], out: &mut Vec<Instance>) {
        let s = self.s;
        for p in all {
            // 1 = an der Grenze, ab der sie verschwindet
            let d = p.xform.w_axis.truncate().distance(self.eye) / p.far;
            if d >= self.limit || self.grass && p.variation >= thin(d) * s.amount || s.cut.contains(&p.id) {
                continue;
            }
            // Wie breit etwas wird, verrät sein Abstand zu seinesgleichen
            let reach = if self.grass { 0.3 } else { self.flora.kinds[p.kind as usize].desc.spacing * 0.25 };
            if self.plan.is_some_and(|t| !t.free(p.xform.w_axis.truncate().xz(), reach)) {
                continue;
            }
            let Some((mesh, cards)) = self.models[p.kind as usize][p.model as usize] else { continue };
            // Kurz vor der Grenze schrumpfen, sonst springt es ins Bild
            let size = ((1.0 - d / self.limit) * 7.0).min(1.0);
            let mut i = Instance::new(mesh, p.xform * Mat4::from_scale(Vec3::splat(size.max(0.02))));
            (i.variation, i.snow) = (p.variation, s.snow);
            let (wind, detail);
            (wind, i.rt, i.tint, detail) = if self.grass {
                let g = &self.flora.grasses[p.kind as usize].desc;
                (true, false, dyed(g.tint), g.detail)
            } else {
                let k = &self.flora.kinds[p.kind as usize].desc;
                (k.wind, k.rt, shade(k, p.hue, p.variation), k.detail)
            };
            if wind {
                i.flags |= I_WIND;
            }
            // Dünne Blätter verschwinden in groben Stufen, und große Lappen statt Laub sieht man weit
            i.lod_bias = detail * if cards { 1.5 } else { 1.0 };
            out.push(i);
        }
    }
}
/// Farbe eines Dings: Der vierte Wert sagt, wie stark sie wirkt
fn dyed(t: [f32; 3]) -> [f32; 4] {
    [t[0], t[1], t[2], (t != [1.0; 3]) as u8 as f32]
}
/// Farbe einer Pflanze: zwischen den beiden ihrer Art, dazu heller oder dunkler, gelber oder blauer
fn shade(d: &PlantDesc, hue: f32, variation: f32) -> [f32; 4] {
    if d.vary <= 0.0 && d.tint_to.is_none() {
        return dyed(d.tint);
    }
    let own = Vec3::from(d.tint);
    let mix = own.lerp(d.tint_to.map_or(own, Vec3::from), hue);
    let (warm, light) = ((hue * 2.0 - 1.0) * d.vary, ((variation * 5.37).fract() * 2.0 - 1.0) * d.vary);
    let c = mix * (1.0 + 0.4 * light) * Vec3::new(1.0 + 0.35 * warm, 1.0 + 0.1 * warm, 1.0 - 0.4 * warm);
    c.max(Vec3::ZERO).extend(1.0).to_array()
}
