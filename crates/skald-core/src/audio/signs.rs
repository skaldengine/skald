//! Was in diesem Bild zu hören ist, als Liste für Zeichen auf dem Bildschirm. Liest nur die Aufträge, die noch auf den
//! Ton warten: Das geht auch ohne Lautsprecher und zeigt nie etwas, das dieser Rechner nicht gesagt bekam.
use super::{book::Book, hear::fall, play::ONCE};
use crate::world::{AudioCmd, Ring, World};
use glam::Vec3;
use skald_sound::gain;

/// Darunter hört es niemand (-46 dB)
const FAINT: f32 = 0.005;
/// So viel bleibt hinter einer Wand
const WALL: f32 = 0.35;

pub struct Sign {
    pub name: String,
    pub pos: Vec3,
    /// Das Ding, an dem der Klang hängt, 0 = keins
    pub on: u32,
    /// Lautstärke beim Hörer, 1 = wie aufgenommen
    pub loud: f32,
    pub hidden: bool,
}
/// Einmalige Klänge mit einem Ort. Mehrere Schichten vom selben Fleck sind einer, die lauteste nennt ihn
pub fn signs(w: &World, ear: Vec3) -> Vec<Sign> {
    let mut all: Vec<Sign> = vec![];
    for c in &w.audio {
        let (AudioCmd::Play { how, .. } | AudioCmd::Hit { how, .. }) = c else { continue };
        let Some((pos, on)) = place(w, how) else { continue };
        let far = pos.distance(ear);
        let (name, loud) = match c {
            AudioCmd::Play { name, .. } => (name.as_str(), level(&w.book, name, how, far)),
            AudioCmd::Hit { what, surface, force, .. } => {
                (what.as_str(), struck(&w.book, what, surface, *force, how, far))
            }
            _ => continue,
        };
        if loud < FAINT {
            continue;
        }
        match all.iter_mut().find(|s| s.pos.distance_squared(pos) < 1.0) {
            Some(s) if s.loud >= loud => {}
            Some(s) => (s.name, s.loud) = (name.into(), loud),
            None => all.push(Sign { name: name.into(), pos, on, loud, hidden: false }),
        }
    }
    for s in &mut all {
        s.hidden = behind(w, ear, s);
        s.loud *= if s.hidden { WALL } else { 1.0 };
    }
    all.retain(|s| s.loud >= FAINT);
    all
}
fn place(w: &World, how: &Ring) -> Option<(Vec3, u32)> {
    match how.on.and_then(|id| w.get(id).map(|e| (e.pos, id))) {
        Some((p, id)) => Some((p + how.pos.unwrap_or(Vec3::ZERO), id)),
        None => how.pos.map(|p| (p, 0)),
    }
}
fn level(b: &Book, name: &str, how: &Ring, far: f32) -> f32 {
    let r = b.sound.get(name);
    let size = how.size.or(r.and_then(|r| r.size));
    let old = size.map_or(ONCE, |s| (s * 60.0).clamp(20.0, 600.0));
    let range = how.range.or(r.and_then(|r| r.range)).unwrap_or(old);
    how.vol.unwrap_or(1.0) * gain(r.map_or(0.0, |r| r.volume)) * fall(far, size, range).max(how.least.unwrap_or(0.0))
}
/// Die lauteste Schicht aus `[[pair]]`
fn struck(b: &Book, what: &str, surface: &str, force: f32, how: &Ring, far: f32) -> f32 {
    let force = force.clamp(0.0, 1.0);
    let Some(all) = b.meet(what, surface) else { return level(b, what, how, far) * force };
    let of = all.iter().filter(|p| (p.force[0]..=p.force[1]).contains(&force));
    of.map(|p| level(b, &p.sound, how, far) * gain(p.volume) * (0.25 + 0.75 * force)).fold(0.0, f32::max)
}
fn behind(w: &World, ear: Vec3, s: &Sign) -> bool {
    let way = s.pos - ear;
    let far = way.length();
    // Kurz davor zählt nicht mehr: Das ist die Figur, von der er kommt, oder der Boden unter ihr
    if far < 1.5 {
        return false;
    }
    let soil = w.height.as_deref().filter(|h| ear.y > h.at(ear.x, ear.z) - 0.05);
    w.phys.ray(ear, way / far, far - 0.8, soil).is_some_and(|h| h.entity == 0 || h.entity != s.on)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::book::{Pair, SoundRule};
    #[test]
    fn what_is_far_away_or_turned_down_counts_less() {
        let mut b = Book::default();
        let shot = SoundRule { size: Some(2.0), range: Some(300.0), ..Default::default() };
        b.sound.insert("shot".into(), shot);
        b.sound.insert("whisper".into(), SoundRule { volume: -30.0, ..Default::default() });
        let at = |n: &str, d: f32| level(&b, n, &Ring::default(), d);
        assert!(at("shot", 1.0) == 1.0 && at("shot", 50.0) < 0.05 && at("shot", 50.0) > FAINT);
        assert!(at("whisper", 1.0) < 0.05);
        assert_eq!(at("unknown", ONCE), 0.0);
    }
    #[test]
    fn a_step_is_as_loud_as_its_loudest_layer() {
        let mut b = Book::default();
        let heel = Pair { sound: "heel".into(), volume: 0.0, pitch: 1.0, force: [0.0, 1.0] };
        b.pair.insert("boot/stone".into(), vec![heel]);
        let hard = struck(&b, "boot", "stone", 1.0, &Ring::default(), 2.0);
        assert!(hard > struck(&b, "boot", "stone", 0.2, &Ring::default(), 2.0) && hard > 0.5);
    }
}
