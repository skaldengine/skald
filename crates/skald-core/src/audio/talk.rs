//! Gespräche im Netz: das Mikrofon des Spielers hier und die Stimmen der anderen. Was hereinkommt und hinausgeht,
//! liegt in `Others::calls`, verschickt wird es von `net`.
use super::{
    Audio,
    bus::plain,
    item::{Clip, Owner},
};
use crate::world::{Call, Calls, Ring, World};
use glam::Vec3;
use skald_sound::talk::{Caller, Live, Mic, PAUSE, Packer, level};
use std::{collections::BTreeMap, sync::Arc};

/// Leiser ist kein Wort (-48 dB)
const FAINT: f32 = 0.004;
/// So lange darf jemand Luft holen, ohne dass es ein neuer Satz ist (s)
const BREATH: f32 = 0.6;
/// So lange bleibt das Gerät danach noch belegt, ohne aufzunehmen: Es aufzumachen dauert, und dann fehlte jedes Mal das
/// erste Wort
const OPEN: f32 = 20.0;
/// So lange nach einem verlorenen Mikrofon der nächste Versuch, danach jedes Mal doppelt so lange, höchstens das Letzte
const RETRY: [f32; 2] = [2.0, 60.0];
/// So lange gilt ohne einen neuen Schritt des Spiels, dass er reden will
const STALE: f32 = 0.25;
/// So lange nach dem letzten Wort ist eine Stimme vergessen
const GONE: f32 = 3.0;
/// Name in `sound.toml`: `[sound.players]` stellt ein, wie alle Mitspieler klingen
const NAME: &str = "players";
/// Hier ist an einer Figur der Mund
const MOUTH: Vec3 = Vec3::new(0.0, 1.6, 0.0);

pub(super) struct Talk {
    /// `off`, `auto` oder ein Gerät
    name: String,
    mic: Option<Mic>,
    /// Sekunden, bis ein verlorenes wieder aufgemacht wird, und wie lange das beim letzten Mal war
    again: (f32, f32),
    /// Bits je Sekunde, für die er gemacht ist
    packer: Option<(i32, Packer)>,
    /// Nummer des nächsten Stücks
    n: u16,
    /// Sekunden seit dem letzten Wort, und seit er nicht mehr reden will
    still: f32,
    idle: f32,
    /// Je Platz seine Stimme und die Sekunden, seit etwas kam
    people: BTreeMap<usize, (Caller, f32)>,
}
impl Default for Talk {
    fn default() -> Self {
        let (still, idle, people) = (f32::INFINITY, 0.0, BTreeMap::new());
        Self { name: "off".into(), mic: None, again: (0.0, 0.0), packer: None, n: 0, still, idle, people }
    }
}
impl Talk {
    pub fn line(&mut self, seat: usize) -> Option<Live> {
        self.people.get_mut(&seat).map(|p| p.0.line())
    }
    /// Darf das Mikrofon in diesem Bild aufnehmen? Nur, wenn der Spieler eines gewählt hat und gerade reden will, in
    /// einem Spiel mit `[voice]`, das verbunden ist und läuft. Sonst sagt `net` nichts davon. Zurück kommt die Datenrate
    fn may(&self, c: &mut Calls, dt: f32) -> Option<i32> {
        c.able = self.name != "off";
        c.since += dt;
        c.talk.filter(|_| c.able && c.since <= STALE + dt)
    }
    /// Vom Mikrofon holen, was der Spieler sagt
    fn listen(&mut self, w: &mut World, dt: f32) {
        let c = &mut w.others.calls;
        self.again.0 -= dt;
        let rate = self.may(c, dt);
        c.records = rate.is_some();
        let Some(rate) = rate else {
            (c.own, self.still) = (0.0, f32::INFINITY);
            self.idle += dt;
            if self.idle > OPEN || self.mic.as_ref().is_some_and(Mic::is_lost) {
                self.mic = None;
            }
            self.mic.iter_mut().for_each(|m| m.listen(false));
            return;
        };
        self.idle = 0.0;
        if self.mic.as_ref().is_some_and(Mic::is_lost) {
            let long = (self.again.1 * 2.0).clamp(RETRY[0], RETRY[1]);
            (self.mic, self.again, c.own) = (None, (long, long), 0.0);
        }
        if self.mic.is_none() && self.again.0 <= 0.0 {
            self.mic = Mic::open(plain(&self.name)).ok();
        }
        if self.packer.as_ref().is_none_or(|p| p.0 != rate) {
            self.packer = Packer::new(rate).ok().map(|p| (rate, p));
        }
        let (Some(m), Some((_, p))) = (&mut self.mic, &mut self.packer) else { return };
        m.listen(true);
        while let Some(x) = m.frame() {
            self.again = (0.0, 0.0);
            let loud = level(&x);
            c.own = if loud > FAINT { loud } else { 0.0 };
            if loud > FAINT {
                if self.still > BREATH {
                    self.n = self.n.wrapping_add(PAUSE);
                }
                self.still = 0.0;
            } else {
                self.still += 0.02;
            }
            if self.still > BREATH {
                continue;
            }
            c.said.extend(p.pack(&x).map(|b| (self.n, b)));
            self.n = self.n.wrapping_add(1);
        }
    }
}
impl Audio {
    /// Mikrofon des Spielers: `off`, `auto` oder ein Name aus [`super::microphones`]. Es nimmt nur auf, während er redet
    pub fn microphone(&mut self, name: &str) {
        if self.talk.name != name {
            (self.talk.name, self.talk.mic, self.talk.again) = (name.into(), None, (0.0, 0.0));
        }
    }
    pub(super) fn run_talk(&mut self, w: &mut World, dt: f32) {
        if !self.tape {
            self.talk.listen(w, dt);
        }
        for c in std::mem::take(&mut w.others.calls.heard) {
            if !self.talk.people.contains_key(&c.seat) {
                let Ok(p) = Caller::new() else { continue };
                self.talk.people.insert(c.seat, (p, 0.0));
            }
            if let Some(p) = self.talk.people.get_mut(&c.seat) {
                p.0.hear(c.n, &c.data);
                p.1 = 0.0;
            }
            self.give_voice(&c, w);
        }
        w.others.calls.loud.clear();
        for (k, (c, since)) in &mut self.talk.people {
            if *since < 0.2 {
                w.others.calls.loud.insert(*k, c.level);
            }
            *since += dt;
        }
        while let Some(k) = self.talk.people.iter().find(|p| p.1.1 > GONE).map(|p| *p.0) {
            self.talk.people.remove(&k);
            self.stop(&Owner::Caller(k), 0.1);
        }
    }
    /// Wo die Stimme herkommt
    fn give_voice(&mut self, c: &Call, w: &World) {
        let (owner, on) = (Owner::Caller(c.seat), c.from.filter(|id| w.get(*id).is_some()));
        let how = Ring { on, pos: on.map(|_| MOUTH), range: Some(c.range), priority: Some(90.0), ..Default::default() };
        if let Some(k) = self.items.iter().position(|i| i.owner == owner && !i.leaving) {
            self.items[k].place = self.place(&how, w);
            return;
        }
        let mut i = self.build(owner, NAME, Clip::Live(c.seat), &how, w);
        (i.level, i.goal, i.looped) = (1.0, 1.0, true);
        // Schneller spielen hieße, dass der Vorrat ausgeht
        i.rule = Arc::new(super::book::SoundRule { doppler: 0.0, ..(*i.rule).clone() });
        self.items.push(i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc};
    #[test]
    fn the_microphone_only_records_while_the_player_wants_to_talk() {
        let (mut t, mut c) = (Talk::default(), Calls { talk: Some(24_000), ..Default::default() });
        assert!(t.may(&mut c, 0.02).is_none(), "no microphone was chosen");
        t.name = "auto".into();
        (c.talk, c.since) = (None, 0.0);
        assert!(t.may(&mut c, 0.02).is_none(), "nobody wants to talk");
        (c.talk, c.since) = (Some(24_000), 0.0);
        assert!(t.may(&mut c, 0.02).is_some());
        // Das Spiel hält an, während die Taste gedrückt ist
        assert!((0..60).filter(|_| t.may(&mut c, 0.02).is_some()).count() < 16);
    }
    #[test]
    fn a_player_is_heard_from_where_the_figure_stands() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.input.dt = 0.02;
        let mut a = Audio::tape(&[]).unwrap();
        let mut p = Packer::new(24_000).unwrap();
        let mut loud = 0.0f32;
        for n in 0..60u16 {
            let x = std::array::from_fn(|i| 0.3 * ((n as usize * 960 + i) as f32 * 0.04).sin());
            let data = p.pack(&x).unwrap();
            w.others.calls.heard.push(Call { seat: 3, n, data, from: None, range: 20.0 });
            a.update(&mut w);
            loud = a.record(0.02).iter().fold(loud, |m, x| m.max(x.abs()));
            assert!(w.others.calls.heard.is_empty() && w.others.calls.loud.contains_key(&3));
        }
        assert!(loud > 0.05, "{loud}");
        assert_eq!(a.items.len(), 1);
        // Er schweigt: Bald ist von ihm nichts mehr übrig
        for _ in 0..200 {
            a.update(&mut w);
            a.record(0.02);
        }
        assert!(a.items.is_empty() && a.talk.people.is_empty() && w.others.calls.loud.is_empty());
    }
}
