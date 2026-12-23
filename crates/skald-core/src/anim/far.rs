//! Wer weit weg ist, bekommt seltener eine neue Haltung. Dazwischen gleitet er von der vorigen zur letzten, sodass er
//! nicht ruckelt, nur einen Wimpernschlag hinterher ist. Auch wenn sich ändert, wie oft er dran ist, springt nichts: Es
//! geht immer von der gezeigten Haltung aus weiter.
use super::{
    Animator, Rig,
    motion::{Crowd, Gift},
};
use glam::{Mat4, Quat, Vec3};
use std::sync::Arc;

/// `every` zählt in Bildern dieser Länge. Bei mehr Bildern je Sekunde bleiben entsprechend mehr ohne neue Haltung
const FRAME: f32 = 1.0 / 60.0;
/// Mehr Bilder als so überbrückt niemand, auch nicht in Zeitlupe
const MOST: f32 = 24.0;

#[derive(Clone, Default)]
pub(super) struct Far {
    /// Vorige und letzte Haltung, von der Figur aus gesehen
    from: Vec<(Quat, Vec3)>,
    to: Vec<(Quat, Vec3)>,
    /// Waffen in den Händen
    held: [Mat4; 2],
    /// Sekunden seit der letzten Haltung
    wait: f32,
    /// So weit ist sie von `from` nach `to`, 0..1, und so weit kommt sie je Bild
    k: f32,
    step: f32,
    on: bool,
    /// Gleich wird ohnehin zwischen zwei Haltungen gemischt: Was `solve` für die Karte schriebe, sieht niemand
    pub late: bool,
    /// Finger und alles andere, was starr am Körper hängt, folgt ohne eigene Rechnung
    light: bool,
    /// Haltungen, die sich ferne Figuren teilen, solange diese dabei sein darf
    pub crowd: Option<Arc<Crowd>>,
    pub gift: Option<Gift>,
    /// Trug zuletzt die Haltung einer anderen, und welche Füße dabei standen
    pub alike: bool,
    pub down: [bool; 2],
}
/// Ort, Blickrichtung und Größe der Figur
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
}
impl Stand {
    pub(super) fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw.to_radians())
    }
    /// Knochen, wie sie von hier aus aussehen
    fn seen(&self, global: &[(Quat, Vec3)], out: &mut Vec<(Quat, Vec3)>) {
        let back = self.turn().inverse();
        out.clear();
        out.extend(global.iter().map(|g| (back * g.0, back * (g.1 - self.pos))));
    }
}
/// Haltung zwischen zwei anderen
fn mid(a: &(Quat, Vec3), b: &(Quat, Vec3), k: f32) -> (Quat, Vec3) {
    (a.0.lerp(b.0, k), a.1.lerp(b.1, k))
}
/// Neue Haltung in jedem wievielten Bild, wenn eines `dt` Sekunden dauert
fn frames(every: u32, dt: f32) -> f32 {
    if every <= 1 || dt <= 0.0 { every as f32 } else { (every as f32 * FRAME / dt).round().clamp(1.0, MOST) }
}

impl Animator {
    /// Ist es Zeit für eine neue Haltung, wenn nur jedes `every`-te Bild (bei 60 je Sekunde) eine bekommt? Dann, für wie
    /// viele Sekunden. Sonst zeigt die Figur etwas zwischen den letzten beiden. `id` verteilt viele auf die Bilder.
    pub fn due(&mut self, every: u32, id: u32, dt: f32, s: Stand) -> Option<f32> {
        let n = frames(every, dt);
        let last = self.stand.replace(s);
        if n <= 1.0 || self.is_fresh() {
            let wait = self.far.as_mut().filter(|f| f.on).map_or(0.0, |f| {
                (f.on, f.late) = (false, false);
                std::mem::take(&mut f.wait)
            });
            return Some(dt + wait);
        }
        let f = self.far.get_or_insert_with(Default::default);
        (f.step, f.k) = (1.0 / n, if f.on { f.k } else { 1.0 });
        if !f.on {
            (f.on, f.wait) = (true, 0.0);
            // Von der gezeigten Haltung aus geht es weiter. Versetzt, damit nicht alle im selben Bild dran sind
            let last = last.filter(|l| l.pos.distance(s.pos) < 1.0);
            last.unwrap_or(s).seen(&self.global, &mut f.to);
            f.k = (id % n as u32) as f32 / n + 1.0;
        }
        f.wait += dt;
        if f.k > 0.999 {
            // Was über das Ganze hinausgeht, ist der Versatz vom Anfang
            f.k = (f.k - 1.0).max(0.0);
            f.late = true;
            return Some(f.wait);
        }
        f.k = (f.k + f.step).min(1.0);
        self.past.clone_from(&self.global);
        self.between(s);
        None
    }
    /// Nach dem Rechnen: die neue Haltung merken und von der gezeigten aus dorthin gleiten. `light`: so fern, dass
    /// niemand mehr Finger erkennt
    pub fn rested(&mut self, s: Stand, light: bool) {
        let Some(mut f) = self.far.take() else { return };
        f.crowd = None;
        if !f.on {
            self.far = Some(f);
            return;
        }
        (f.late, f.light) = (false, light);
        std::mem::swap(&mut f.from, &mut f.to);
        s.seen(&self.global, &mut f.to);
        if f.from.len() != f.to.len() {
            f.from.clone_from(&f.to);
        }
        for k in 0..2 {
            let (r, p) = self.global[self.rig.arm[k].c];
            f.held[k] = Mat4::from_rotation_translation(r, p).inverse() * self.weapon[k];
        }
        (f.k, f.wait) = ((f.k + f.step).min(1.0), 0.0);
        self.far = Some(f);
        self.between(s);
    }
    /// Zwischen den beiden Haltungen zeigen
    fn between(&mut self, s: Stand) {
        let Some(f) = self.far.take() else { return };
        let (q, rig) = (s.turn(), self.rig.clone());
        let mut set = |b: usize| {
            let m = mid(&f.from[b], &f.to[b], f.k);
            self.global[b] = ((q * m.0).normalize(), s.pos + q * m.1);
            self.skin_bone(b, s.scale);
        };
        if f.light {
            rig.core.iter().for_each(|b| set(*b));
            self.trail(&rig, s.scale);
        } else {
            (0..rig.bind.len()).for_each(set);
        }
        for i in 0..2 {
            let (r, p) = self.global[self.rig.arm[i].c];
            self.weapon[i] = Mat4::from_rotation_translation(r, p) * f.held[i];
        }
        self.far = Some(f);
    }
    /// Was starr an einem anderen Knochen hängt, bewegt die Haut genau wie dieser
    fn trail(&mut self, rig: &Rig, scale: f32) {
        for &(b, on) in &rig.tips {
            let (q, p) = self.global[on];
            self.global[b] = (q, p + q * ((rig.bind[b] - rig.bind[on]) * scale));
            self.skin[b] = self.skin[on];
        }
    }
    /// Wird die Haltung dieses Bildes noch mit einer anderen gemischt?
    pub(super) fn mixes(&self) -> bool {
        self.far.as_ref().is_some_and(|f| f.late)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::Clip;
    use skald_asset::{Bone, motion::Skeleton};

    fn figure() -> Animator {
        let s = Skeleton::human();
        let bone =
            |i: usize| Bone { name: s.names[i].clone(), parent: s.parent[i], pos: s.offset[i], rot: Quat::IDENTITY };
        let bones: Vec<_> = (0..s.len()).map(bone).collect();
        let mut a = Animator::new(Arc::new(Rig::new(&bones).unwrap()), Arc::new(Clip::empty()));
        a.fresh = false;
        a
    }
    /// Der Kopf wandert gleichmäßig nach vorne, einen Meter je Sekunde. Gibt zurück, wo er in jedem Bild zu sehen war
    fn walk(every: impl Fn(usize) -> u32, dt: f32, n: usize) -> (Vec<f32>, usize) {
        let mut a = figure();
        let s = Stand { pos: Vec3::ZERO, yaw: 0.0, scale: 1.0 };
        let (mut seen, mut new) = (vec![], 0);
        for i in 0..n {
            if a.due(every(i), 0, dt, s).is_some() {
                a.global.iter_mut().for_each(|g| *g = (Quat::IDENTITY, Vec3::Z * (i as f32 * dt)));
                a.rested(s, false);
                new += 1;
            }
            seen.push(a.global[5].1.z);
        }
        (seen, new)
    }
    #[test]
    fn a_change_of_rate_never_jumps() {
        let dt = 1.0 / 60.0;
        let rates = [1, 2, 6, 3, 8, 4, 2, 1];
        let (seen, new) = walk(|i| rates[i / 20], dt, 160);
        assert!(new < 90, "{new} poses");
        for w in seen.windows(2).take(139) {
            let step = (w[1] - w[0]) / dt;
            assert!((-0.01..2.6).contains(&step), "{step} times as fast, {seen:?}");
        }
        assert!((seen[159] - 159.0 * dt).abs() < 1e-4, "close by it shows the pose of this frame");
    }
    #[test]
    fn it_runs_evenly_and_never_far_behind() {
        for (dt, want) in [(1.0 / 60.0, 6), (1.0 / 120.0, 12), (1.0 / 30.0, 3)] {
            let (seen, new) = walk(|_| 6, dt, 120);
            assert!((new as i32 - 120 / want).abs() <= 2, "{new} poses at {dt}");
            for (i, w) in seen.windows(2).enumerate().skip(30) {
                assert!(((w[1] - w[0]) / dt - 1.0).abs() < 0.02, "{i}: {:?}", w);
                assert!(i as f32 * dt - w[0] < 0.11, "{i}: too late");
            }
        }
    }
}
