//! Das Bild eines Dings in 2D auf der Leitung: welches, welche Bewegung seit wann, und was ein Skript an den Knochen
//! einer Figur gedreht, gezielt und getauscht hat. Knochen und Teile sind hier Nummern: Beide Seiten lesen dieselbe
//! Datei.
use super::{F, FINE, Seen, TURN, same_since};
use crate::flat::Sprite;
use glam::{Vec2, Vec3};
use skald_net::share::Value;
use skald_scene::flat2d::{Clip, Player, puppet::Rig};
use std::sync::{Arc, Once};

/// Ein gedrehter Knochen je Feld: seine Nummer ab 1 und Grad
pub const BONES: [F; 6] = [F::Bone1, F::Bone2, F::Bone3, F::Bone4, F::Bone5, F::Bone6];
/// Das Ziel des wievielten `[reach.x]`: Ort und ob es eines gibt
pub const REACHES: [F; 4] = [F::Reach1, F::Reach2, F::Reach3, F::Reach4];

/// Sekunde des Servers, in der die Bewegung bei 0 war. Bei einer, die sich wiederholt, zählt eine Runde wie die andere,
/// sonst wäre jede eine Nachricht wert. Was stillsteht, sagt stattdessen, wo
fn since(p: &Player, clips: &[Clip], now: f64) -> f64 {
    let (t, speed) = (p.time(clips) as f64, p.speed as f64);
    let Some(c) = clips.get(p.clip).filter(|_| speed > 0.0) else { return (t * FINE).round() };
    let begun = now - t / speed;
    let begun = if c.once { begun } else { begun.rem_euclid(c.len() as f64 / speed) };
    ((begun * FINE).round() as i64).rem_euclid(TURN) as f64
}
/// Gegenstück dazu: Wo in der Bewegung ist man zur Sekunde `now`? Einmalige können schon vorbei sein
fn second(c: &Clip, since: f64, rate: f32, now: f64) -> f32 {
    if rate <= 0.0 {
        return (since / FINE) as f32;
    }
    let ago = now - since / FINE;
    if c.once {
        let turn = TURN as f64 / FINE;
        let ago = (ago + turn * 0.5).rem_euclid(turn) - turn * 0.5;
        return (ago * rate as f64).max(0.0) as f32;
    }
    (ago * rate as f64).rem_euclid(c.len() as f64) as f32
}
fn over(s: &Sprite) -> Option<&Player> {
    s.rig.as_deref().filter(|r| !r.leaves())?.over.as_ref()
}
/// Mehr Knochen, als auf die Leitung passen: einmal sagen
fn too_many(what: &str, most: usize) {
    static TOLD: Once = Once::new();
    TOLD.call_once(|| {
        log::warn!("net: only the first {most} {what} of a figure are shared, see docs/en/networking.md")
    });
}
pub fn value(f: F, s: &Sprite, now: f64) -> Option<Value> {
    let clips = &s.drawn.sheet.clips;
    Some(match f {
        F::Image => Value::Text(s.desc.image.clone()),
        F::Clip => Value::Text(s.clip().into()),
        F::Since => Value::Number(since(Some(&s.play).filter(|p| !p.done)?, clips, now)),
        F::Rate => Value::Number(s.play.speed as f64),
        F::Hold => Value::Bool(s.play.done),
        F::Flip => Value::Number((s.desc.flip as u8 + s.desc.flop as u8 * 2) as f64),
        F::Alpha => Value::Number(s.alpha as f64),
        F::Over => Value::Text(over(s).map_or(String::new(), |o| clips[o.clip].name.clone())),
        F::OverSince => Value::Number(since(over(s)?, clips, now)),
        F::OverRate => Value::Number(over(s)?.speed as f64),
        F::Worn => Value::Text(worn(s.rig.as_deref()?)),
        _ => return mark(f, s.rig.as_deref()?),
    })
}
fn mark(f: F, r: &Rig) -> Option<Value> {
    if let Some(k) = BONES.iter().position(|b| *b == f) {
        let mut turned = r.add.iter().enumerate().filter(|a| *a.1 != 0.0).skip(k);
        let one = turned.next().map(|(i, a)| Vec3::new(i as f32 + 1.0, short(a.to_degrees()), 0.0));
        if k + 1 == BONES.len() && turned.next().is_some() {
            too_many("turned bones", BONES.len());
        }
        return Some(Value::Vector(one.unwrap_or(Vec3::ZERO)));
    }
    let k = REACHES.iter().position(|b| *b == f)?;
    if k + 1 == REACHES.len() && r.targets.iter().skip(k + 1).any(Option::is_some) {
        too_many("goals of [reach.name]", REACHES.len());
    }
    Some(Value::Vector(r.targets.get(k).copied().flatten().map_or(Vec3::ZERO, |t| t.extend(1.0))))
}
/// Dieselbe Drehung zwischen -180 und 180 Grad
fn short(a: f32) -> f32 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}
/// Getauschte Teile, je zwei Zahlen: welches, und ab 1, wessen Bild. 0 = keines
fn worn(r: &Rig) -> String {
    let all = r.worn.iter().enumerate().filter_map(|(i, w)| Some(format!("{i} {}", (*w)?.map_or(0, |n| n + 1))));
    all.collect::<Vec<_>>().join(" ")
}
/// Alles, was sich an einem Bild ohne Knochen von selbst ändern kann
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    drawn: usize,
    clip: usize,
    start: Start,
    look: (bool, bool, bool, f32, f32),
}
/// Nur gerundet dasselbe ist auch dasselbe
#[derive(Clone, Debug)]
struct Start(i32);
impl PartialEq for Start {
    fn eq(&self, o: &Self) -> bool {
        same_since(self.0, o.0)
    }
}
impl Art {
    pub fn of(s: &Sprite, now: f64) -> Self {
        let start = if s.play.done { 0.0 } else { since(&s.play, &s.drawn.sheet.clips, now) };
        Self {
            drawn: Arc::as_ptr(&s.drawn) as *const () as usize,
            clip: s.play.clip,
            start: Start(start as i32),
            look: (s.play.done, s.desc.flip, s.desc.flop, s.alpha, s.play.speed),
        }
    }
}

/// Eine Bewegung, wie sie beim Server läuft
struct Run {
    clip: usize,
    at: f32,
    len: f32,
    once: bool,
    rate: f32,
}
impl Run {
    /// Gleich oder schon vorbei. Wer hier schon fertig ist, fängt nicht noch einmal an
    fn ends(&self) -> bool {
        self.once && self.at > self.len - 0.1
    }
    /// Läuft `p` hier genauso? Sonst dorthin springen. `true`: Beim Server begann sie von vorn
    fn tune(&self, p: &mut Player, clips: &[Clip]) -> bool {
        p.speed = self.rate;
        let d = (p.time(clips) - self.at.min(self.len)).abs();
        let d = if self.once { d } else { d.min(self.len - d) };
        let anew = self.once && d > 0.35;
        // Was angehalten ist, steht auf den Punkt genau
        let most = if self.rate > 0.0 { 0.1 } else { 0.01 };
        if !anew && d > most {
            p.seek(clips, self.at);
        }
        anew
    }
}
impl Seen<'_> {
    /// Ohne Mischen, wie Zahlen und Texte daneben, die sich nicht mischen lassen
    fn held(&self, f: F) -> Option<Value> {
        let at = &self.mirror.plans[self.copy.plan].fields[self.parts[f as usize]?];
        let c = if self.span.k >= 1.0 { self.span.b } else { self.span.a };
        Some(at.kind.unpack(&c[at.span()], &self.mirror.texts))
    }
    fn held_text(&self, f: F) -> Option<String> {
        self.held(f).and_then(|v| if let Value::Text(t) = v { Some(t) } else { None })
    }
    fn held_number(&self, f: F) -> Option<f64> {
        self.held(f).and_then(|v| if let Value::Number(n) = v { Some(n) } else { None })
    }
    /// Beide Stände eines Felds, dazwischen liegt der Augenblick
    fn pair(&self, f: F) -> Option<(Vec3, Vec3)> {
        let at = &self.mirror.plans[self.copy.plan].fields[self.parts[f as usize]?];
        let of = |c: &[i32]| at.kind.unpack(&c[at.span()], &self.mirror.texts);
        if let (Value::Vector(a), Value::Vector(b)) = (of(self.span.a), of(self.span.b)) { Some((a, b)) } else { None }
    }
    pub fn image(&self) -> Option<String> {
        self.held_text(F::Image).filter(|t| !t.is_empty())
    }
    /// `None`: wird nicht geteilt. `Some(None)`: keine
    fn run(&self, [name, since, rate]: [F; 3], clips: &[Clip], now: f64) -> Option<Option<Run>> {
        let name = self.held_text(name)?;
        let (since, rate) = (self.held_number(since)?, self.held_number(rate)? as f32);
        let Some(i) = clips.iter().position(|c| c.name == name) else { return Some(None) };
        let c = &clips[i];
        Some(Some(Run { clip: i, at: second(c, since, rate, now), len: c.len(), once: c.once, rate }))
    }
    /// Alles außer dem Bild selbst. `now`: gezeigter Augenblick in Sekunden. `own`: Seine Bewegung, seine Richtung und
    /// seine Knochen bestimmt hier das Skript
    pub fn paint(&self, s: &mut Sprite, now: f64, own: bool) {
        if let Some(a) = self.number(F::Alpha) {
            s.alpha = a as f32;
        }
        if own {
            return;
        }
        if let Some(n) = self.held_number(F::Flip).map(|n| n as u8) {
            (s.desc.flip, s.desc.flop) = (n & 1 != 0, n & 2 != 0);
        }
        let drawn = s.drawn.clone();
        let clips = &drawn.sheet.clips;
        if let Some(Some(r)) = self.run([F::Clip, F::Since, F::Rate], clips, now) {
            play(s, clips, &r, self.held(F::Hold) == Some(Value::Bool(true)));
        }
        let Some(rig) = s.rig.as_deref_mut() else { return };
        match self.run([F::Over, F::OverSince, F::OverRate], clips, now) {
            Some(Some(r)) => play_over(rig, clips, &r),
            Some(None) => {
                // Eine einmalige, die hier gleich von selbst endet, meldet das noch
                let ends = |o: &Player| clips[o.clip].once && o.time(clips) > clips[o.clip].len() - 0.3;
                if rig.over.as_ref().is_some_and(|o| !ends(o)) {
                    rig.play_over(None, false);
                }
            }
            None => {}
        }
        self.marks(rig);
    }
    fn marks(&self, rig: &mut Rig) {
        let k = self.span.k;
        if self.parts[F::Bone1 as usize].is_some() {
            rig.add.fill(0.0);
        }
        for (a, b) in BONES.iter().filter_map(|f| self.pair(*f)) {
            let now = if k < 1.0 { a } else { b };
            let turn = if a.x == b.x { a.y + short(b.y - a.y) * k } else { now.y };
            if let Some(add) = (now.x.round() as usize).checked_sub(1).and_then(|i| rig.add.get_mut(i)) {
                *add = turn.to_radians();
            }
        }
        for (f, t) in REACHES.iter().zip(&mut rig.targets) {
            let Some((a, b)) = self.pair(*f) else { continue };
            let both = a.z > 0.5 && b.z > 0.5;
            let v = if both {
                a.lerp(b, k)
            } else if k < 1.0 {
                a
            } else {
                b
            };
            *t = (v.z > 0.5).then(|| Vec2::new(v.x, v.y));
        }
        if let Some(t) = self.held_text(F::Worn) {
            rig.worn.fill(None);
            let all: Vec<usize> = t.split(' ').filter_map(|n| n.parse().ok()).collect();
            let most = rig.worn.len();
            for p in all.chunks_exact(2).filter(|p| p[1] <= most) {
                if let Some(w) = rig.worn.get_mut(p[0]) {
                    *w = Some(p[1].checked_sub(1));
                }
            }
        }
    }
}
/// Dieselbe Bewegung an derselben Stelle wie beim Server
fn play(s: &mut Sprite, clips: &[Clip], r: &Run, hold: bool) {
    let same = s.play.clip == r.clip;
    if hold {
        // Endet sie hier gleich von selbst, meldet sie das noch
        let soon = same && s.play.time(clips) > r.len - 0.3;
        if !s.play.done && !soon || !same {
            let _ = s.go(&clips[r.clip].name, Some(r.rate), true);
            s.play.finish(clips);
        }
        return;
    }
    let anew = if same && !s.play.done { r.tune(&mut s.play, clips) } else { !r.ends() };
    if anew {
        let _ = s.go(&clips[r.clip].name, Some(r.rate), true);
        s.play.seek(clips, r.at);
    }
}
fn play_over(rig: &mut Rig, clips: &[Clip], r: &Run) {
    let runs = !rig.leaves();
    let anew = match rig.over.as_mut().filter(|o| runs && o.clip == r.clip && !o.done) {
        Some(o) => r.tune(o, clips),
        None => !r.ends(),
    };
    if anew {
        rig.play_over(Some(r.clip), true);
        rig.over.iter_mut().for_each(|o| {
            o.speed = r.rate;
            o.seek(clips, r.at);
        });
    }
}
