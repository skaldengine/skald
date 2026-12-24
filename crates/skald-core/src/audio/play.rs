//! Klänge beginnen: Regeln nachschlagen, Fassung wählen, Zahl begrenzen.
use super::{
    Audio, Bus,
    book::SoundRule,
    item::{Clip, Item, Owner, Place},
    ready,
    shape::Shape,
};
use crate::{
    scene::Rng,
    world::{Ring, World},
};
use glam::Vec3;
use skald_sound::{gain, mixer::Params, synth};
use std::sync::Arc;

/// Hörweite, wenn niemand etwas sagt, wie sie Skripte seit jeher kennen
pub(super) const ONCE: f32 = 30.0;
const LOOP: f32 = 20.0;
/// Tiefer spielt der Mischer nichts ab. Ein Klang ohne Tempo käme nie zu seinem Ende
pub(super) const SLOWEST: f32 = 0.05;
/// Größe der Quelle nach ihrer Regel. Ohne jede wäre sie an ihrem Ort unendlich laut
pub(super) fn span(size: Option<f32>) -> Option<f32> {
    size.map(|s| s.max(0.01))
}
/// Hörweite nach der Regel, wenn der Auftrag keine nennt
pub(super) fn reach(owner: &Owner, r: &SoundRule, size: Option<f32>) -> f32 {
    let old = if *owner == Owner::Nobody { ONCE } else { LOOP };
    r.range.unwrap_or(size.map_or(old, |s| (s * 60.0).clamp(20.0, 600.0))).max(0.1)
}

pub(super) fn senseless(name: &str) -> String {
    format!("Sound '{name}' is left out: its volume, place or another value is not a number")
}

/// Fassungen eines Klangs in zufälliger Folge
#[derive(Default)]
pub(super) struct Bag {
    left: Vec<usize>,
    last: Option<usize>,
}
impl Bag {
    /// Erst wenn alle dran waren, kommt eine wieder, und nie zweimal hintereinander dieselbe
    fn draw(&mut self, all: usize, r: &mut Rng) -> usize {
        self.left.retain(|k| *k < all);
        if self.left.is_empty() {
            self.left = (0..all).collect();
            for i in (1..all).rev() {
                self.left.swap(i, (r.next() % (i as u64 + 1)) as usize);
            }
            if all > 1 && self.left.last() == self.last.as_ref() {
                self.left.swap(0, all - 1);
            }
        }
        let k = self.left.pop().unwrap_or(0);
        self.last = Some(k);
        k
    }
}
impl Audio {
    /// Einmaliger Klang
    pub(super) fn play(&mut self, name: &str, how: &Ring, w: &World) {
        if !how.is_whole() {
            return self.tell(senseless(name));
        }
        let Some(mut i) = self.make(Owner::Nobody, name, how, w) else { return };
        i.level = how.vol.unwrap_or(1.0).max(0.0);
        i.goal = i.level;
        // Was weit weg geschieht, sieht man, bevor man es hört
        let far = i.at.filter(|_| i.size.is_some()).map_or(0.0, |p| p.distance(self.ear_by(p, w)) / skald_sound::SPEED);
        i.wait = how.delay.max(0.0) + if far > 0.04 { far } else { 0.0 };
        if self.crowded(name, &i.rule.clone()) {
            return;
        }
        self.last.insert(name.into(), self.clock);
        self.items.push(i);
    }
    /// Zu dicht hintereinander oder zu viele zugleich? Für einen neuen macht der leiseste alte Platz
    fn crowded(&mut self, name: &str, r: &SoundRule) -> bool {
        if self.last.get(name).is_some_and(|t| self.clock - t < r.every) {
            return true;
        }
        let same = |i: &&mut Item| i.name == name && !i.looped && !i.leaving;
        if self.items.iter_mut().filter(same).count() >= r.max
            && let Some(i) = self.items.iter_mut().filter(same).min_by(|a, b| a.loud.total_cmp(&b.loud))
        {
            i.leave(0.03);
        }
        false
    }
    /// Dauerklang beginnen oder ändern, wenn er schon läuft
    pub(super) fn keep(&mut self, owner: Owner, name: &str, vol: f32, fade: f32, how: &Ring, w: &World) {
        let vol = vol * how.vol.unwrap_or(1.0);
        if !vol.is_finite() || !how.is_whole() {
            return self.tell(senseless(name));
        }
        if let Some(k) = self.items.iter().position(|i| i.owner == owner && !i.leaving) {
            if self.items[k].name == name {
                let place = self.place(how, w);
                let i = &mut self.items[k];
                i.left = None;
                i.fade_to(vol, fade);
                if how.path.is_empty() {
                    i.place = place;
                }
                i.pitch = (how.pitch.unwrap_or(1.0) * i.rule.pitch).max(SLOWEST);
                i.values = how.values.unwrap_or(i.values);
                i.range = how.range.map_or(i.range, |r| r.max(0.1));
                return;
            }
            // Gleicher Schlüssel, anderer Klang: überblenden
            self.items[k].leave(fade);
        }
        let Some(mut i) = self.make(owner, name, how, w) else { return };
        i.looped = true;
        i.fade_to(vol, fade);
        self.items.push(i);
    }
    pub(super) fn stop(&mut self, o: &Owner, fade: f32) {
        self.items.iter_mut().filter(|i| i.owner == *o && !i.leaving).for_each(|i| i.leave(fade));
    }
    /// Zwei Dinge treffen aufeinander: Schichten aus `[[pair]]`, sonst ein gerechneter Schlag
    pub(super) fn hit(&mut self, what: &str, surface: &str, force: f32, how: &Ring, w: &World) {
        let (book, vol) = (self.book.clone(), how.vol.unwrap_or(1.0));
        let force = force.clamp(0.0, 1.0);
        if let Some(all) = book.meet(what, surface) {
            for p in all.iter().filter(|p| (p.force[0]..=p.force[1]).contains(&force)) {
                let loud = vol * gain(p.volume) * (0.25 + 0.75 * force);
                let pitch = Some(how.pitch.unwrap_or(1.0) * p.pitch);
                self.play(&p.sound, &Ring { vol: Some(loud), pitch, ..how.clone() }, w);
            }
            return;
        }
        let kind = |n: &str| {
            let s = &book.surfaces;
            s.index(n).map(|i| s.get(i).strike.clone()).filter(|k| !k.is_empty())
        };
        for (k, share) in [(kind(what), 1.0), (kind(surface), 0.7)] {
            if let Some(k) = k {
                let v = how.values.unwrap_or([force, 1.0, 0.5, 0.3 + 0.6 * force]);
                let how = Ring { vol: Some(vol * share), values: Some(v), ..how.clone() };
                self.play(&format!("{}{k}", synth::PREFIX), &how, w);
            }
        }
    }
    pub(super) fn place(&self, how: &Ring, w: &World) -> Place {
        match (how.on, how.pos) {
            _ if how.path.len() > 1 => Place::Along(Arc::new(Shape::path(&how.path)), 0),
            (Some(id), off) if w.get(id).is_some() => Place::On(id, off.unwrap_or(Vec3::ZERO)),
            (_, Some(p)) => Place::At(p),
            _ => Place::Flat,
        }
    }
    pub(super) fn make(&mut self, owner: Owner, name: &str, how: &Ring, w: &World) -> Option<Item> {
        let rule = self.book.sound.get(name).cloned().unwrap_or_default();
        let clip = self.choose(name, &rule)?;
        Some(self.build(owner, name, clip, how, w))
    }
    pub(super) fn build(&mut self, owner: Owner, name: &str, clip: Clip, how: &Ring, w: &World) -> Item {
        let rule = Arc::new(self.book.sound.get(name).cloned().unwrap_or_default());
        let place = self.place(how, w);
        let at = match &place {
            Place::At(p) => Some(*p),
            Place::On(id, off) => w.get(*id).map(|e| e.pos + *off),
            _ => None,
        };
        let bus_name = how.bus.clone().or_else(|| rule.bus.clone()).unwrap_or_else(|| {
            let key = if let Owner::Key(k) | Owner::Air(k, _) = &owner { k.as_str() } else { "" };
            match owner {
                Owner::Voice | Owner::Caller(_) => Bus::Voice,
                // Was rollt und rutscht, ist ein Geräusch, auch wenn es andauert
                Owner::Nobody | Owner::Body(_) => Bus::of(key, name, false),
                _ => Bus::of(key, name, true),
            }
            .name()
            .into()
        });
        let bus = self.book.desk.bus(&bus_name).unwrap_or_else(|e| {
            self.tell(format!("Sound '{name}': {e:#}"));
            0
        });
        let size = span(how.size.or(rule.size));
        let range = how.range.map_or_else(|| reach(&owner, &rule, size), |r| r.max(0.1));
        let mut any = |by: f32| 1.0 + by * (self.rng.f() * 2.0 - 1.0);
        let pitch = how.pitch.unwrap_or(1.0) * rule.pitch * any(rule.vary_pitch);
        let loud = gain(rule.volume + (any(1.0) - 1.0) * rule.vary);
        Item {
            owner,
            name: name.into(),
            clip,
            bus,
            bus_name,
            place,
            gain: loud,
            pitch: pitch.max(SLOWEST),
            values: how.values.unwrap_or(rule.values),
            size,
            range,
            least: how.least.unwrap_or(0.0),
            sky: false,
            priority: how.priority.unwrap_or(rule.priority),
            level: 0.0,
            goal: 0.0,
            rate: 0.0,
            looped: false,
            clock: 0.0,
            fresh: true,
            held: 0.0,
            wait: how.delay.max(0.0),
            length: f32::INFINITY,
            leaving: false,
            left: None,
            voice: None,
            sent: Params::default(),
            shaped: [f32::NAN; 4],
            route: Default::default(),
            heard: Default::default(),
            taps: Default::default(),
            at,
            doppler: 1.0,
            followed: [1.0; 2],
            loud: 0.0,
            turn: self.next,
            rule,
        }
    }
    fn choose(&mut self, name: &str, r: &SoundRule) -> Option<Clip> {
        if let Some(kind) = name.strip_prefix(synth::PREFIX).or_else(|| {
            let f = r.files.first()?;
            f.strip_prefix(synth::PREFIX)
        }) {
            if !synth::names().any(|n| n == kind) {
                let have: Vec<_> = synth::names().collect();
                self.tell(format!("There is no sound '{name}'. Available after synth: are {}", have.join(", ")));
                return None;
            }
            return Some(Clip::Synth { kind: kind.into(), seed: self.rng.next() as u32 });
        }
        let own = [name.to_string()];
        let files = if r.files.is_empty() { &own[..] } else { &r.files[..] };
        let mut all = vec![];
        for f in files {
            all.extend((0..self.lib.versions(f)).map(|k| (f, k)));
        }
        let some = !all.is_empty();
        // Eine kaputte Fassung macht die anderen nicht stumm
        all.retain(|(f, k)| !self.lib.is_broken(f, *k));
        if all.is_empty() {
            if some {
                self.tell(ready::unreadable(name));
            }
            return None;
        }
        let k = self.bags.entry(name.into()).or_default().draw(all.len(), &mut self.rng);
        all.get(k).map(|(f, k)| Clip::File { name: f.to_string(), version: *k })
    }
    /// Eine Meldung nur einmal
    pub(super) fn tell(&mut self, m: String) {
        if !self.missing.contains(&m) {
            log::warn!("{m}");
            self.missing.push(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_never_repeat_at_once_and_all_get_their_turn() {
        let (mut b, mut r) = (Bag::default(), Rng(3));
        let v: Vec<usize> = (0..300).map(|_| b.draw(5, &mut r)).collect();
        assert!(v.windows(2).all(|w| w[0] != w[1]));
        assert!(v.chunks(5).all(|c| (0..5).all(|k| c.contains(&k))));
        assert_eq!(b.draw(1, &mut r), 0);
    }
}
