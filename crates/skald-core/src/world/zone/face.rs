//! Was aus der Ferne für eine Zone dasteht: ein Modell des Spiels oder die Fernsicht, die die Engine aus ihr gemacht hat.
//! Ist die echte da, vergeht es in Punkten, und kommt zurück, bevor sie geht.
use super::{State, World, Zone};
use crate::assets::{Assets, Needs};
use glam::Vec3;
use std::hash::{DefaultHasher, Hash, Hasher};

/// So viele Bilder dauert der Übergang
pub(super) const FADE: u32 = 40;
/// So lange wartet er höchstens auf Netze und Texturen, die noch unterwegs sind
const LATE: u32 = 300;

#[derive(Default)]
pub(super) struct Face {
    pub id: Option<u32>,
    /// So weit ist es vergangen, in Bildern
    gone: u32,
    /// So lange wartet es schon darauf, dass die echte Zone zu sehen ist
    late: u32,
    /// Seit so vielen Bildern ist die Kamera weiter weg als `near`
    pub idle: u32,
}
/// Was alle Zonen einer Welt gemeinsam haben
#[derive(Default)]
pub(in crate::world) struct Horizon {
    /// Fernsichten liegen immer auf der Karte, wie grob, entscheidet ihre Entfernung
    pub(super) need: Needs,
    /// Prüfsumme davon
    pub(super) key: u64,
    /// So schnell ist die Kamera, in m/s
    pub(super) speed: Vec3,
    /// Von der Zone, die da ist, fehlt auf der Karte noch etwas
    short: bool,
}
/// Wie viele Zonen es gibt, und wie es um sie steht
#[derive(serde::Serialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct ZoneCount {
    pub all: usize,
    pub here: usize,
    pub coming: usize,
    /// Eigene Fernsichten auf der Karte. Orte aus derselben Datei teilen sich oft eine
    pub far_views: usize,
}

impl World {
    /// Die Zonen der Szene anlegen, alle noch fern
    pub(in crate::world) fn plan_zones(&mut self, a: &Assets) {
        let names = a.outlooks(&self.scene, self.height.as_ref());
        let mut need = Needs::default();
        for (desc, far) in self.scene.zone.clone().into_iter().zip(names) {
            let auto = desc.is_auto();
            let mut model = if auto { far.unwrap_or_default() } else { desc.stand_in.clone() };
            if auto && !model.is_empty() && !need.models.contains(&model) {
                match a.outlook_needs(&model) {
                    Ok(n) => need.add(&n),
                    Err(e) => {
                        log::warn!("Zone '{}' has no far view: {e:#}", desc.scene);
                        model.clear();
                    }
                }
            }
            // Auch ohne Modell gibt es das Ding: Sonst hätte alles danach auf einem Server andere Nummern
            let id = (!desc.stand_in.is_empty()).then(|| {
                let id = self.add("", &model);
                let e = self.entities.last_mut().unwrap();
                (e.pos, e.rt) = (desc.pos, auto);
                e.prev = e.xform();
                id
            });
            let (scene, need, state) = Default::default();
            let face = Face { id, ..Default::default() };
            self.zones.push(Zone { desc, state, face, height: None, scene, need, fields: vec![] });
        }
        let mut h = DefaultHasher::new();
        need.models.hash(&mut h);
        let key = if need.models.is_empty() { 0 } else { h.finish() };
        self.horizon = Horizon { need, key, ..Default::default() };
    }
    /// Die Grafik meldet, ob von den Zonen noch etwas unterwegs ist: So lange bleibt ihre Fernsicht stehen
    pub fn await_zones(&mut self, short: bool) {
        self.horizon.short = short;
    }
    /// Einmal je Bild. `now`: ohne Übergang
    pub(super) fn tend_faces(&mut self, now: bool) {
        let short = self.horizon.short;
        for k in 0..self.zones.len() {
            let z = &mut self.zones[k];
            let Some(id) = z.face.id else { continue };
            let old = z.face.gone;
            z.face.turn(matches!(z.state, State::Here(_)), short, now);
            let gone = z.face.gone;
            if gone != old
                && let Some(e) = self.get_mut(id)
            {
                (e.visible, e.dissolve) = (gone < FADE, 0.0 - gone as f32 / FADE as f32);
            }
        }
    }
    pub fn zone_count(&self) -> ZoneCount {
        let of = |f: fn(&&Zone) -> bool| self.zones.iter().filter(f).count();
        ZoneCount {
            all: self.zones.len(),
            here: of(|z| z.in_world()),
            coming: of(|z| matches!(z.state, State::Coming(..))),
            far_views: self.horizon.need.models.len(),
        }
    }
}
impl Face {
    fn turn(&mut self, here: bool, short: bool, now: bool) {
        self.late = if here { self.late.saturating_add(1) } else { 0 };
        self.gone = match here {
            true if now => FADE,
            true if short && self.late < LATE => self.gone,
            true => (self.gone + 1).min(FADE),
            false if now => 0,
            false => self.gone.saturating_sub(1),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_far_view_waits_for_the_real_zone_and_is_back_before_it_goes() {
        let mut f = Face::default();
        let mut run = |n: u32, here, short| {
            (0..n).for_each(|_| f.turn(here, short, false));
            f.gone
        };
        assert_eq!(run(100, true, true), 0, "its meshes are not there yet");
        assert_eq!(run(FADE, true, false), FADE);
        assert_eq!(run(FADE - 1, false, false), 1);
        assert_eq!(run(1, false, true), 0);
        assert_eq!(run(LATE + FADE, true, true), FADE, "it does not wait for ever");
    }
    #[test]
    fn a_cut_shows_no_transition() {
        let mut f = Face::default();
        f.turn(true, true, true);
        assert_eq!(f.gone, FADE);
        f.turn(false, false, true);
        assert_eq!(f.gone, 0);
    }
}
