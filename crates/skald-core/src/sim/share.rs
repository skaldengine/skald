//! Eine Simulation, die mehrere sehen: Beim Server hängt hier, wer was schon weiß, beim Gast, was er davon hört und
//! worum er bittet. Wie die Pakete reisen, steht in `net/serve/sim.rs` und `net/follow/sim.rs`.
use super::Living;
use crate::world::{Event, World};
use anyhow::{Result, bail};
use skald_sim::{
    Happening, Sim,
    desc::{ShareDesc, ShareWay},
    share::{Guest, Heard, Host, Viewer, Wish},
    together::{Book, Mate, is_together},
};
use std::{
    collections::BTreeSet,
    mem::{discriminant, take},
    panic::{AssertUnwindSafe, catch_unwind},
};

/// Sekunden, bis ein Gast noch einmal um alles bittet
const AGAIN: f32 = 5.0;
/// Sekunden, bis er dieselbe Geschwindigkeit noch einmal verlangt: Skripte setzen sie gern in jedem Bild
const HUSH: f32 = 1.0;

/// Sekunden ohne eine Runde Pakete, bis der Server aufhört mitzuschreiben
const QUIET: f32 = 5.0;

#[derive(Default)]
pub(crate) struct Share {
    host: Option<Host>,
    /// Beim Server für die, die mitrechnen
    book: Book,
    /// Wer von ihnen nicht mitkommt und lieber nur zusieht
    news: BTreeSet<usize>,
    quiet: f32,
    guest: Option<Guest>,
    /// Beim Gast, wenn er selbst mitrechnet
    mate: Option<Mate>,
    /// Bitten, die noch zum Server müssen
    asks: Vec<Wish>,
    wait: f32,
    /// Vor Kurzem verlangt, von jeder Sorte das Letzte
    hushed: Vec<(Wish, f32)>,
    /// Beim Gast: was er hier selbst gespielt hat, wie es im Spielstand stand. Die Stadt des Servers ersetzt es nicht
    pub(super) own: Option<String>,
    broke: bool,
}
impl Share {
    /// Ein Bild weiter: selbst gerechnet, oder dem Server nach
    pub(super) fn advance(&mut self, s: &mut Sim, follows: bool, dt: f32) {
        if !follows {
            if let Some(g) = self.guest.take() {
                self.safely(s, |_, s| g.take_over(s));
            }
            if let Some(m) = self.mate.take() {
                self.safely(s, |_, s| m.take_over(s));
            }
            // Ab jetzt ist es seine
            self.own = None;
            self.quiet += dt;
            if self.quiet > QUIET && !self.book.is_empty() {
                self.end(s);
            }
            s.advance(dt);
            return;
        }
        self.host = None;
        self.wait = (self.wait - dt).max(0.0);
        self.hushed.retain_mut(|h| {
            h.1 -= dt;
            h.1 > 0.0
        });
        self.safely(s, |me, s| match &mut me.mate {
            Some(m) => m.advance(s, dt),
            None => me.guest.get_or_insert_with(Guest::default).advance(s, dt),
        });
        self.trouble();
    }
    fn safely<T>(&mut self, s: &mut Sim, work: impl FnOnce(&mut Self, &mut Sim) -> T) -> Option<T> {
        let done = catch_unwind(AssertUnwindSafe(|| work(self, s))).ok();
        if done.is_none() {
            log::warn!("net: the simulation of the server cannot be followed here, starting again with nothing in it");
            if self.mate.is_some() {
                self.asks.push(Wish::News);
            } else if self.wait == 0.0 {
                self.asks.push(Wish::Again);
            }
            (self.guest, self.mate, self.wait, self.broke) = (None, None, AGAIN, true);
            s.blank();
        }
        done
    }
    pub(super) fn broke(&mut self) -> bool {
        take(&mut self.broke)
    }
    /// Der Gast rechnet mit, und so geht es nicht weiter
    fn trouble(&mut self) {
        let Some((why, wish)) = self.mate.as_mut().and_then(Mate::trouble) else { return };
        let then = if wish == Wish::News { "from now on only the server calculates it" } else { "loading it again" };
        log::warn!("net: the simulation: {why}, {then}");
        self.asks.push(wish);
    }
    pub(super) fn note(&mut self, all: &[Happening]) {
        if let Some(h) = &mut self.host {
            h.note(all);
        }
    }
    /// Was der Server ablehnte, erfährt das Skript
    pub(super) fn refused(&mut self) -> impl Iterator<Item = Event> + use<> {
        let mut all = self.guest.as_mut().map(|g| std::mem::take(&mut g.refused)).unwrap_or_default();
        all.extend(self.mate.iter_mut().flat_map(|m| std::mem::take(&mut m.refused)));
        all.into_iter().map(|(what, why)| Event::Refused { what, why })
    }
    /// Eine Bitte, die gar nicht erst hinausging
    pub fn deny(&mut self, w: &Wish, why: String) {
        let to = match (&mut self.mate, &mut self.guest) {
            (Some(m), _) => &mut m.refused,
            (_, Some(g)) => &mut g.refused,
            _ => return,
        };
        to.push((w.what().into(), why));
    }
    /// `true`: Alles, was vorher galt, ist vorbei
    fn hear(&mut self, s: &mut Sim, b: &[u8]) -> bool {
        let heard = self.safely(s, |me, s| {
            if is_together(b) {
                me.guest = None;
                return me.mate.get_or_insert_with(Mate::default).hear(s, b);
            }
            let refused = me.mate.take().map(|m| m.end(s)).unwrap_or_default();
            let g = me.guest.get_or_insert_with(Guest::default);
            g.refused.extend(refused);
            g.hear(s, b)
        });
        let Some(heard) = heard else { return self.broke() };
        self.trouble();
        let why = match heard {
            Ok(h) if h != Heard::Lost => return h == Heard::Anew,
            Ok(_) => "its beginning is missing".to_string(),
            Err(e) => format!("{e:#}"),
        };
        if self.wait == 0.0 {
            log::warn!("net: the simulation of the server cannot be followed, asking for all of it: {why}");
            self.wait = AGAIN;
            self.asks.push(Wish::Again);
        }
        false
    }
    /// Weiß der Gast schon, wie es beim Server aussieht?
    fn started(&self) -> bool {
        self.guest.as_ref().is_some_and(|g| g.started) || self.mate.as_ref().is_some_and(|m| m.started)
    }
    /// Wie viel davon schon da ist, 0 bis 1
    pub fn loaded(&self) -> f32 {
        self.mate.as_ref().map_or(self.started() as u32 as f32, Mate::loaded)
    }
    /// Beim Server: Niemand sieht mehr zu
    pub fn end(&mut self, s: &mut Sim) {
        (self.host, self.book, self.news) = (None, Book::default(), BTreeSet::new());
        self.book.look(s);
    }
    /// Beim Server: einmal, bevor er für diese Runde packt
    pub fn look(&mut self, s: &mut Sim, d: &ShareDesc, who: Changed) {
        for k in who.gone.iter().chain(&who.anew).chain(&who.news) {
            self.book.forget(*k);
            self.host.iter_mut().for_each(|h| h.forget(*k));
        }
        self.news.retain(|k| !who.gone.contains(k));
        self.news.extend(who.news);
        self.quiet = 0.0;
        self.book.look(s);
        if d.way == ShareWay::Together && self.news.is_empty() {
            self.host = None;
        } else {
            self.host.get_or_insert_with(|| Host::new(s, d.near)).look(s);
        }
    }
    pub fn pack(&mut self, s: &mut Sim, to: Viewer) -> Result<Vec<u8>> {
        let along = s.desc.share().way == ShareWay::Together && !self.news.contains(&to.seat);
        match &mut self.host {
            _ if along => self.book.pack(s, to),
            Some(h) => h.pack(s, to),
            None => bail!("nobody looked at the simulation yet"),
        }
    }
    /// Beim Gast: Bitten, die noch zum Server müssen
    pub fn asks(&mut self) -> Vec<Wish> {
        std::mem::take(&mut self.asks)
    }
}
/// Plätze, bei denen sich seit der letzten Runde etwas geändert hat
#[derive(Default)]
pub(crate) struct Changed {
    pub gone: Vec<usize>,
    /// Sie brauchen alles noch einmal
    pub anew: Vec<usize>,
    /// Sie wollen nicht mehr mitrechnen
    pub news: Vec<usize>,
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
        if !s.started() {
            return true;
        }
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
        let last = (&wish, s.asks.last());
        if matches!(last, (Wish::Send { ids, .. }, Some(Wish::Send { ids: old, .. })) if ids == old) {
            s.asks.pop();
        }
        s.asks.push(wish);
        true
    }
    /// Beim Server: tun, worum der Gast auf Platz `seat` bat. `no`: Das Skript ist dagegen
    pub fn grant(&mut self, seat: usize, wish: &Wish, no: Option<String>) {
        let what = wish.what();
        let open = self.sim.desc.share.as_ref().is_none_or(|s| s.ask.iter().any(|a| a == what));
        let no = no.or_else(|| (!open).then(|| "the server does not allow this".into()));
        let why = no.or_else(|| self.sim.grant(wish).err().map(|e| e.to_string()));
        let Some(why) = why else { return };
        self.share.host.iter_mut().for_each(|h| h.refuse(seat, what, why.clone()));
        self.share.book.refuse(seat, what, why);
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
