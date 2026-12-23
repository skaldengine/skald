//! Was auf jeder Haltung liegt, bevor sie an die Knochen geht: Gewicht und Verfassung, Treffer, Atem, Blick.
use super::super::{
    animator::{Animator, Frame, Input},
    life::Beat,
};
use super::RigMap;
use crate::scene::quat_deg;
use glam::Vec3;
use skald_asset::motion::{BonePose, Human as H};

impl Animator {
    /// Treffer, Gewicht, Blick: was auf jeder Haltung liegt. `stands`: welche Füße stehen, und ob andere ihre Haltung
    /// übernehmen, dann schaut sie nirgends hin
    pub(super) fn add_life(
        &mut self,
        f: &Frame,
        p: &mut BonePose,
        look: Option<Vec3>,
        (stands, shared): ([bool; 2], bool),
    ) {
        if p.rot.len() != H::COUNT || f.rig.free.is_some() {
            return;
        }
        let head = p.rot[H::HIPS] * p.rot[H::SPINE] * p.rot[H::CHEST] * p.rot[H::NECK] * p.rot[H::HEAD] * Vec3::NEG_Z;
        let own = (-head.x).atan2(-head.z);
        self.live(f, &Beat { stands, own, looks: look.is_some() || shared }).lay(p);
        let h = self.shake_off(f);
        if h.length_squared() > 1e-8 {
            p.rot[H::SPINE] = quat_deg([h.x * 40.0, h.z * 60.0, -h.x * 50.0]) * p.rot[H::SPINE];
            p.rot[H::HEAD] = quat_deg([0.0, h.z * -50.0, h.x * 30.0]) * p.rot[H::HEAD];
        }
        if let Some(b) = self.breathe(f) {
            let all = [(H::SPINE, b.spine), (H::CHEST, b.chest), (H::HEAD, b.head)];
            let clav = [(H::CLAV[0], b.clav[0]), (H::CLAV[1], b.clav[1])];
            all.into_iter().chain(clav).for_each(|(k, q)| p.rot[k] = (q * p.rot[k]).normalize());
        }
        // Brust in der Welt: von ihr aus wird geblickt
        let chest = f.ry * p.rot[H::HIPS] * p.rot[H::SPINE] * p.rot[H::CHEST];
        let i = Input { look, ..f.i.clone() };
        let g = Frame { rig: f.rig, i: &i, dt: f.dt, ground: f.ground, probe: None, u: f.u, ry: f.ry };
        self.turn_look(&g, chest);
        if self.look.length_squared() > 1e-4 {
            // Wohin der Kopf ohnehin schon schaut, muss er sich nicht noch einmal drehen
            let own = p.rot[H::NECK] * p.rot[H::HEAD] * Vec3::NEG_Z;
            let has = Vec3::new((-own.x).atan2(-own.z).to_degrees(), own.y.asin().to_degrees(), 0.0);
            let share = (self.look.length() / 12.0).min(1.0);
            let need = self.look - has * share * if look.is_some() { 1.0 } else { 0.0 };
            let half = quat_deg([need.x * 0.5, need.y * 0.5, 0.0]);
            p.rot[H::NECK] = half * p.rot[H::NECK];
            p.rot[H::HEAD] = half * p.rot[H::HEAD];
        }
    }
    /// Die Hüfte unter Gewicht, Last oder Treffer verschieben, erst nachdem die Füße ihren Platz haben: Sie bleiben dort
    pub(super) fn sink_in(&mut self, f: &Frame, map: &RigMap, now: &mut BonePose) {
        let by = self.life.now.root;
        if by.length_squared() < 1e-9 {
            return;
        }
        now.root += by;
        map.shift(f.ry * by * f.u, &mut self.global);
    }
}
