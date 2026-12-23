//! Woher jeder Gast die Welt sieht: Danach richtet sich, was er erfährt und was der Server für ihn bereithält.
use super::super::{Net, Role};
use crate::world::World;
use glam::Vec3;

impl Net {
    /// Seine Figur, sonst das, dem er zusieht, sonst seine Kamera. Dazu, ob er dort steht
    pub fn eye_of(&self, w: &World, k: usize) -> Option<(Vec3, bool)> {
        let Role::Serve(s) = &self.role else { return None };
        let p = self.players.get(k)?.as_ref()?;
        let figure = p.figure.and_then(|f| w.get(f));
        let watched = p.watching.and_then(|f| w.get(f)).map(|e| (e.pos, false));
        let eye = || s.seats.get(k).filter(|s| s.ready).map(|s| (s.eye, false));
        figure.map(|e| (e.pos, true)).or(watched).or_else(eye)
    }
    /// Wer vor demselben Bildschirm als Erster sitzt. Meistens er selbst
    pub(in crate::net) fn first_of(&self, k: usize) -> usize {
        if self.is_local(k) {
            return self.me.unwrap_or(k);
        }
        let Role::Serve(s) = &self.role else { return k };
        s.seats.get(k).and_then(|s| s.with).unwrap_or(k)
    }
    /// Auf dem Server: Um jeden Mitspieler ist die Welt da, nicht nur um die Kamera hier
    pub fn surround(&self, w: &mut World) {
        let all: Vec<_> = match &self.role {
            Role::Serve(_) => {
                let far = self.crowd().filter(|(k, _)| !self.is_local(*k));
                far.filter_map(|(k, _)| self.eye_of(w, k).map(|(p, stands)| (k, p, stands))).collect()
            }
            _ => vec![],
        };
        w.others.set(all.into_iter());
    }
}
