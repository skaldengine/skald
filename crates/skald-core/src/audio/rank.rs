//! Wer wirklich gerechnet wird: die lautesten und wichtigsten. Alle anderen laufen stumm mit und kosten nichts.
use super::{
    Audio,
    hear::{self, Spot},
    item::{Clip, Item, Place},
};
use crate::{acoustics::Acoustics, world::World};
use glam::Mat3;
use skald_sound::{
    mixer::{Feed, Msg, Params, Voice},
    synth,
};

/// Darunter ist nichts zu hören (-60 dB)
const SILENT: f32 = 0.001;
/// So viele bekommen in jedem Bild frische Hindernisse, die anderen reihum
const CLOSE: usize = 12;
const ROUND: u32 = 4;
/// So viele haben einzelne Echos
const ECHOING: usize = 12;

impl Audio {
    pub(super) fn move_items(&mut self, w: &World, dt: f32) {
        let ear = self.ear;
        for i in &mut self.items {
            if let Some(t) = &mut i.left {
                *t -= dt;
                if *t <= 0.0 && !i.leaving {
                    i.leave(2.0);
                }
            }
            let step = i.rate * dt;
            i.level += (i.goal - i.level).clamp(-step, step);
            if std::mem::take(&mut i.fresh) {
                // Sonst wäre ein kurzer Klick in einem langen Bild vorbei, bevor er beginnt
            } else if i.wait > 0.0 {
                i.wait -= dt;
            } else {
                i.clock += dt * i.pitch;
            }
            // Das Ding ist weg: Der Klang verhallt, wo es war
            if let Place::On(id, _) = i.place
                && w.get(id).is_none()
            {
                i.fall_off();
            }
        }
        let over = |i: &Item| (i.leaving && i.level <= 0.0) || (!i.looped && i.voice.is_none() && i.clock > i.last());
        for i in self.items.iter().filter(|i| over(i)) {
            if let Some(v) = i.voice {
                self.board.send(Msg::Stop(v, 0.02));
            }
        }
        self.items.retain(|i| !over(i));
        let values = &self.values;
        for i in &mut self.items {
            let (mut db, mut pitch) = (0.0, 1.0);
            let spot = i.spot(&ear, w);
            for f in &i.rule.by {
                let who = spot.as_ref().map(|s| s.other.map_or(0, |o| o.nr));
                let x = f.at(who.map_or_else(|| values.most(&f.value), |k| values.of(&f.value, k)));
                match f.to {
                    super::book::Target::Volume => db += x,
                    super::book::Target::Pitch => pitch *= x,
                    t => i.values[t as usize - 2] = x,
                }
            }
            i.followed = [skald_sound::gain(db), pitch];
            if let Some(p) = spot.map(|s| s.near).filter(|_| !matches!(i.place, Place::Along(..))) {
                i.shift(p, &ear, dt);
            }
        }
    }
    pub(super) fn rank(&mut self, w: &World) {
        let ear = self.ear;
        let spots: Vec<Option<Spot>> = self.items.iter().map(|i| i.spot(&ear, w)).collect();
        for (i, s) in self.items.iter_mut().zip(&spots) {
            i.loud = i.own() * s.as_ref().map_or(1.0, |s| s.loud);
        }
        let mut order: Vec<usize> = (0..self.items.len()).filter(|k| self.items[*k].worth()).collect();
        // Wer schon läuft, bleibt eher, sonst flackert es an der Grenze
        let value = |i: &Item| i.loud * (0.2 + i.priority / 60.0) * if i.voice.is_some() { 1.3 } else { 1.0 };
        order.sort_by(|a, b| value(&self.items[*b]).total_cmp(&value(&self.items[*a])));
        let m = &self.book.master;
        let (most, fine) = (m.voices.clamp(1, 128), m.fine);
        order.truncate(most);
        let mut real = vec![false; self.items.len()];
        for (nr, k) in order.into_iter().enumerate() {
            real[k] = true;
            self.sound(k, nr, nr < fine, spots[k].as_ref(), w);
        }
        for (i, r) in self.items.iter_mut().zip(real) {
            if !r && let Some(v) = i.voice.take() {
                self.board.send(Msg::Stop(v, 0.15));
                // Sonst schlüge es ein zweites Mal, sobald er wieder an der Reihe ist
                if i.is_struck() {
                    i.length = 0.0;
                }
            }
        }
    }
    /// Einen hörbaren Klang nachführen oder anfangen
    fn sound(&mut self, k: usize, nr: usize, fine: bool, s: Option<&Spot>, w: &World) {
        let i = &mut self.items[k];
        i.turn = i.turn.wrapping_add(1);
        let room = w.acoustics.as_deref();
        let other = s.and_then(|s| s.other);
        let new = i.voice.is_none();
        if let (Some(a), Some(s)) = (room, s)
            && (new || nr < CLOSE || i.turn.is_multiple_of(ROUND))
        {
            let own = if let Place::On(id, _) = i.place { id } else { 0 };
            let by = other.map(|o| (o.nr, o.pos));
            i.heard = a.hear(w, by, s.src, own, i.size.unwrap_or(0.5), &mut i.route);
            if let (Some(o), Some(around)) = (other, &mut i.heard.around) {
                around.2 = o.turn * around.2;
            }
            if nr < ECHOING && i.rule.space > 0.0 && (new || (i.turn + nr as u32).is_multiple_of(6)) {
                let (size, range) = (i.size, i.range);
                i.taps = a.echoes(w, by, s.src, &|d| hear::fall(d, size, range * 2.5));
                if let Some(o) = other {
                    i.taps.iter_mut().for_each(|t| t.dir = o.turn * t.dir);
                }
                // Hinter der Wand kommen auch die Echos nur so weit an wie der Klang selbst, und dumpf
                let h = &i.heard;
                let rest = h.around.map_or(h.direct[1], |a| a.0[1].max(h.direct[1]));
                let (seen, clear) = (1.0 - h.hidden * (1.0 - rest), 1.0 - h.hidden * 0.7);
                i.taps.iter_mut().for_each(|t| (t.gain, t.clear) = (t.gain * seen, t.clear * clear));
            }
        }
        // Was keinen Ort hat, hört am besten, wer am freiesten steht
        let who = if s.is_some() { other.map_or(0, |o| o.nr) } else { room.map_or(0, Acoustics::freest) };
        let r = room.map(|a| (&a.near(who).room, a.share(who)));
        let mut p = match (s, r) {
            (Some(s), r) => i.params(s, &self.ear, r),
            (None, Some(r)) if matches!(i.place, Place::Outside) => {
                let turn = who.checked_sub(1).and_then(|k| w.other_ears().nth(k)).map_or(Mat3::IDENTITY, |o| o.1);
                i.outside(&self.ear, r, turn)
            }
            _ => {
                let gain = i.own() * i.inside(r.map(|r| r.0));
                Params { gain, pitch: i.pitch * i.followed[1], ..Default::default() }
            }
        };
        p.fine = fine;
        if new {
            return self.start(k, p, nr < ECHOING && room.is_some());
        }
        let v = i.voice.unwrap();
        if p != i.sent {
            i.sent = p;
            self.board.send(Msg::Set(v, p));
        }
        if i.shaped != i.values && matches!(i.clip, Clip::Synth { .. }) {
            i.shaped = i.values;
            self.board.send(Msg::Shape(v, i.values));
        }
    }
    fn start(&mut self, k: usize, p: Params, echo: bool) {
        let i = &mut self.items[k];
        if i.leaving {
            // Wer geht, fängt nicht mehr an
            return;
        }
        let feed = match &i.clip {
            Clip::Synth { kind, seed } => synth::make(kind, *seed, i.values).map(Feed::Synth),
            Clip::Live(seat) => self.talk.line(*seat).map(Feed::Live),
            Clip::File { name, version } => {
                // Noch nicht geladen: im nächsten Bild wieder
                let Some(s) = self.lib.get(name, *version, self.tape) else {
                    return i.hold();
                };
                i.length = s.secs();
                if !i.looped && i.clock > i.length {
                    return;
                }
                let from = if i.looped { i.clock % i.length.max(0.01) } else { i.clock };
                match self.board.feed(&s, i.looped, if from < 0.05 { 0.0 } else { from }) {
                    Ok(f) => Some(f),
                    Err(e) => {
                        let m = format!("Sound '{}' cannot be played: {e:#}", i.name);
                        i.leave(0.0);
                        return self.tell(m);
                    }
                }
            }
        };
        let Some(feed) = feed else {
            i.leave(0.0);
            return;
        };
        self.next = self.next.wrapping_add(1).max(1);
        let late = i.clock > 0.05 || i.looped;
        let (placed, fade) = (!matches!(i.place, Place::Flat), if late { 0.03 } else { 0.0 });
        let v = Voice::new(self.next, i.bus, feed, placed, p, i.wait, fade, echo);
        (i.voice, i.sent, i.shaped) = (Some(self.next), p, i.values);
        self.board.send(Msg::Start(Box::new(v)));
    }
}
impl Item {
    /// Lohnt es sich, ihn zu rechnen?
    fn worth(&self) -> bool {
        self.loud > if self.voice.is_some() { SILENT * 0.6 } else { SILENT }
    }
}
