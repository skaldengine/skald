//! Eine Simulation, die mehrere sehen: Beim Server hängt hier, wer was schon weiß, beim Gast, was er davon hört und
//! worum er bittet. Wie die Pakete reisen, steht in `net/serve/sim.rs` und `net/follow/sim.rs`.
use super::Living;
use crate::world::{Event, World};
use anyhow::{Result, bail};
use skald_sim::{
    Happening, Sim,
    share::{Guest, Heard, Host, Viewer, Wish},
};
use std::mem::discriminant;

/// Sekunden, bis ein Gast noch einmal um alles bittet
const AGAIN: f32 = 5.0;
/// Sekunden, bis er dieselbe Geschwindigkeit noch einmal verlangt: Skripte setzen sie gern in jedem Bild
const HUSH: f32 = 1.0;

#[derive(Default)]
pub(crate) struct Share {
    host: Option<Host>,
    guest: Option<Guest>,
    wait: f32,
    /// Vor Kurzem verlangt, von jeder Sorte das Letzte
    hushed: Vec<(Wish, f32)>,
    /// Beim Gast: was er hier selbst gespielt hat, wie es im Spielstand stand. Die Stadt des Servers ersetzt es nicht
    pub(super) own: Option<String>,
}
impl Share {
    /// Ein Bild weiter: selbst gerechnet, oder dem Server nach
    pub(super) fn advance(&mut self, s: &mut Sim, follows: bool, dt: f32) {
        if !follows {
            if let Some(g) = self.guest.take() {
                g.take_over(s);
            }
            // Ab jetzt ist es seine
            self.own = None;
            s.advance(dt);
            return;
        }
        self.host = None;
        self.wait = (self.wait - dt).max(0.0);
        self.hushed.retain_mut(|h| {
            h.1 -= dt;
            h.1 > 0.0
        });
        self.guest.get_or_insert_with(Guest::default).advance(s, dt);
    }
    pub(super) fn note(&mut self, all: &[Happening]) {
        if let Some(h) = &mut self.host {
            h.note(all);
        }
    }
    /// Was der Server ablehnte, erfährt das Skript
    pub(super) fn refused(&mut self) -> impl Iterator<Item = Event> + use<> {
        let all = self.guest.as_mut().map(|g| std::mem::take(&mut g.refused)).unwrap_or_default();
        all.into_iter().map(|(what, why)| Event::Refused { what, why })
    }
    /// Eine Bitte, die gar nicht erst hinausging
    pub fn deny(&mut self, w: &Wish, why: String) {
        if let Some(g) = &mut self.guest {
            g.refused.push((w.what().into(), why));
        }
    }
    /// `true`: Alles, was vorher galt, ist vorbei
    fn hear(&mut self, s: &mut Sim, b: &[u8]) -> bool {
        let g = self.guest.get_or_insert_with(Guest::default);
        let why = match g.hear(s, b) {
            Ok(h) if h != Heard::Lost => return h == Heard::Anew,
            Ok(_) => "its beginning is missing".to_string(),
            Err(e) => format!("{e:#}"),
        };
        if self.wait == 0.0 {
            log::warn!("net: the simulation of the server cannot be followed, asking for all of it: {why}");
            self.wait = AGAIN;
            g.asks.push(Wish::Again);
        }
        false
    }
    /// Beim Server: Niemand sieht mehr zu
    pub fn end(&mut self) {
        self.host = None;
    }
    /// Beim Server: einmal, bevor er für diese Runde packt. `gone`: Sie sind weg oder fangen von vorn an
    pub fn look(&mut self, s: &Sim, near: f32, gone: impl Iterator<Item = usize>) {
        let h = self.host.get_or_insert_with(|| Host::new(s, near));
        gone.for_each(|k| h.forget(k));
        h.look(s);
    }
    pub fn pack(&mut self, s: &Sim, to: Viewer) -> Result<Vec<u8>> {
        let Some(h) = &mut self.host else { bail!("nobody looked at the simulation yet") };
        h.pack(s, to)
    }
    /// Beim Gast: Bitten, die noch zum Server müssen
    pub fn asks(&mut self) -> Vec<Wish> {
        self.guest.as_mut().map(|g| std::mem::take(&mut g.asks)).unwrap_or_default()
    }
}
impl Living {
    /// Rechnet sie jemand anderes?
    pub fn follows(&self, w: &World) -> bool {
        w.panes.follows && self.sim.desc.is_shared()
    }
    /// Den Server bitten. `false`: Hier wird selbst entschieden, und niemand ist zu fragen
    pub fn ask(&mut self, w: &World, wish: impl FnOnce() -> Wish) -> bool {
        if !self.follows(w) {
            return false;
        }
        let (wish, c, s) = (wish(), &self.sim.clock, &mut self.share);
        // Bevor der Stand des Servers da ist, richtet das Skript erst ein, was dort längst steht
        let Some(g) = s.guest.as_mut().filter(|g| g.started) else { return true };
        let same = |h: &(Wish, f32)| discriminant(&h.0) == discriminant(&wish);
        let known = match (&wish, s.hushed.iter().find(|h| same(h))) {
            (_, Some(h)) => h.0 == wish,
            (Wish::Speed(v), _) => *v == c.speed,
            (Wish::Pause(v), _) => *v == c.paused,
            _ => false,
        };
        if known {
            return true;
        }
        if matches!(wish, Wish::Speed(_) | Wish::Pause(_)) {
            s.hushed.retain(|h| !same(h));
            s.hushed.push((wish.clone(), HUSH));
        }
        // Einem Zeiger nach: Nur der letzte Ort zählt noch
        let last = (&wish, g.asks.last());
        if matches!(last, (Wish::Send { ids, .. }, Some(Wish::Send { ids: old, .. })) if ids == old) {
            g.asks.pop();
        }
        g.asks.push(wish);
        true
    }
    /// Beim Server: tun, worum der Gast auf Platz `seat` bat. `no`: Das Skript ist dagegen
    pub fn grant(&mut self, seat: usize, wish: &Wish, no: Option<String>) {
        let what = wish.what();
        let open = self.sim.desc.share.as_ref().is_none_or(|s| s.ask.iter().any(|a| a == what));
        let no = no.or_else(|| (!open).then(|| "the server does not allow this".into()));
        let why = no.or_else(|| self.sim.grant(wish).err().map(|e| e.to_string()));
        if let (Some(why), Some(h)) = (why, &mut self.share.host) {
            h.refuse(seat, what, why);
        }
    }
}
impl World {
    /// Beim Gast: was der Server schickte, der Reihe nach
    pub(crate) fn hear_sim(&mut self, all: &[Vec<u8>]) {
        let Some(mut l) = self.sim.take() else { return };
        let mut anew = false;
        if l.follows(self) {
            for b in all {
                anew |= l.share.hear(&mut l.sim, b);
            }
        }
        if anew {
            l.anew(self);
        }
        self.sim = Some(l);
    }
}
