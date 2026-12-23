//! Woher jeder Gast die Welt sieht: Danach richtet sich, was er erfährt und was der Server für ihn bereithält.
use super::super::{Net, Role};
use crate::world::World;
use glam::Vec3;

impl Net {
    /// Seine Figur, sonst seine Kamera
    pub(in crate::net) fn eye_of(&self, w: &World, k: usize) -> Option<(Vec3, bool)> {
        let Role::Serve(s) = &self.role else { return None };
        let figure = self.players.get(k)?.as_ref()?.figure.and_then(|f| w.get(f));
        let eye = || s.seats.get(k).filter(|s| s.ready).map(|s| (s.eye, false));
        figure.map(|e| (e.pos, true)).or_else(eye)
    }
    /// Auf dem Server: Um jeden Mitspieler ist die Welt da, nicht nur um die Kamera hier
    pub fn surround(&self, w: &mut World) {
        let all: Vec<_> = match &self.role {
            Role::Serve(_) => {
                let far = self.seats().filter(|(k, _)| Some(*k) != self.me);
                far.filter_map(|(k, _)| self.eye_of(w, k).map(|(p, stands)| (k, p, stands))).collect()
            }
            _ => vec![],
        };
        w.others.set(all.into_iter());
    }
}
