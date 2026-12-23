//! Was ist eine Aufnahme für die Fortbewegung? Tempo und Richtung sagt ihr Weg, den Rest ihr Name.
use super::super::guess;
use glam::{Quat, Vec3};
use skald_asset::motion::{Library, Take};

/// Einmalige Handlungen und besondere Gangarten: gehören nicht in die gewöhnliche Fortbewegung
const ACTS: [&str; 57] = [
    "attack", "punch", "kick", "slash", "stab", "hit", "death", "die", "dying", "dead", "jump", "fall", "roll",
    "dodge", "climb", "swim", "crawl", "prone", "hang", "ladder", "vault", "throw", "shoot", "fire", "reload", "block",
    "sit", "lie", "lying", "sleep", "getup", "pick", "push", "pull", "open", "wave", "dance", "talk", "taunt", "equip",
    "draw", "sheath", "cast", "react", "stun", "land", "fly", "ride", "drive", "carry", "limp", "injur", "hurt",
    "drunk", "zombie", "tired", "scared",
];
const CROUCH: [&str; 4] = ["crouch", "sneak", "duck", "stealth"];
const GUARD: [&str; 13] = [
    "guard", "combat", "fight", "battle", "armed", "aim", "sword", "rifle", "pistol", "bow", "gun", "shield", "weapon",
];
/// Wer so heißt und unterwegs ist, fährt an, hält, biegt ab oder wendet
const GOES: [&str; 13] =
    ["walk", "run", "jog", "sprint", "strafe", "turn", "start", "stop", "pivot", "step", "circle", "curve", "corner"];

/// „stand_up“ und „idle_to_sit“ sind Übergänge, kein Stehen
const BETWEEN: [&str; 4] = ["up", "down", "to", "from"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Stand,
    /// Geht gleichmäßig geradeaus, Runde für Runde
    Round,
    /// Anfahren, Halten, Wenden, Kurven
    Way,
    Other,
}
/// Haltungen, zwischen denen ein Skript wechselt
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stance {
    Free,
    Guard,
    Crouch,
}
#[derive(Clone, Debug)]
pub struct One {
    pub name: String,
    pub kind: Kind,
    pub stance: Stance,
    /// Meter je Sekunde nach rechts und nach vorn
    pub side: f32,
    pub ahead: f32,
    /// Drehung über die ganze Aufnahme, rad
    pub turn: f32,
}
impl One {
    pub fn speed(&self) -> f32 {
        self.side.hypot(self.ahead)
    }
}
/// Steht das Wort im Namen? Kurze nur als eigenes Wort: In „soldier“ stirbt niemand
fn says(name: &str, word: &str) -> bool {
    let mut parts = name.split(['_', '-']).map(|p| p.trim_end_matches(|c: char| c.is_ascii_digit()));
    parts.any(|p| p != "unarmed" && if word.len() < 4 { p == word } else { p.contains(word) })
}
/// Hält die Figur etwas in der Hand? Gespiegelt wäre es in der falschen
pub fn armed(name: &str) -> bool {
    GUARD.iter().any(|w| says(name, w))
}
pub fn sort(lib: &Library) -> Vec<One> {
    let way: Vec<(&String, &Take, Vec3, f32)> = lib.takes.iter().map(|(n, t)| (n, &**t, pace(t), turn(t))).collect();
    let rounds = |t: &Take, v: Vec3, turn: f32| t.looped && v.length() > 0.4 && turn.abs() < 0.2;
    // Heißen alle Runden nach einer Waffe oder einer Laune, ist das hier das Gewöhnliche
    let usual = |w: &&str| {
        let mut all = way.iter().filter(|(_, t, v, y)| rounds(t, *v, *y)).peekable();
        all.peek().is_some() && all.all(|(n, ..)| says(n, w))
    };
    let odd = |list: &[&'static str]| list.iter().copied().filter(|w| !usual(w)).collect::<Vec<_>>();
    let (acts, crouch, guard) = (odd(&ACTS), odd(&CROUCH), odd(&GUARD));
    let has = |n: &str, l: &[&str]| l.iter().any(|w| says(n, w));
    way.iter()
        .map(|(n, t, v, turn)| {
            let kind = if has(n, &acts) {
                Kind::Other
            } else if rounds(t, *v, *turn) {
                Kind::Round
            } else if guess::stands(n) && !has(n, &BETWEEN) && v.length() < 0.15 && turn.abs() < 0.26 && t.len() > 0.5 {
                Kind::Stand
            } else if has(n, &GOES) && (v.length() > 0.2 || turn.abs() > 0.5) {
                Kind::Way
            } else {
                Kind::Other
            };
            let stance = match n {
                n if has(n, &crouch) => Stance::Crouch,
                n if has(n, &guard) => Stance::Guard,
                _ => Stance::Free,
            };
            One { name: n.to_string(), kind, stance, side: v.x, ahead: -v.z, turn: *turn }
        })
        .collect()
}
/// Mittleres Tempo, gesehen von dort, wohin die Figur im Mittel schaut
fn pace(t: &Take) -> Vec3 {
    let first = t.spot(0);
    let mid = (0..t.frames).map(|i| t.spot(i).yaw - first.yaw).sum::<f32>() / t.frames as f32;
    Quat::from_rotation_y(-mid) * first.to(t.spot(t.frames - 1)).pos / t.len()
}
fn turn(t: &Take) -> f32 {
    t.spot(t.frames - 1).yaw - t.spot(0).yaw
}
