//! Hindernisse: Was dahinter liegt, kommt gedämpft durch die Wand und gebeugt um die Ecke. Der Weg um die Ecke wird
//! aus den Wegen der Raumstrahlen gefunden, straffgezogen und gemerkt, bis er nicht mehr frei ist.
use super::{
    Acoustics, HZ,
    portal::passes,
    trace::{Chain, FAR, soil},
};
use crate::{assets::Height, scene::Rng, world::World};
use glam::Vec3;
use skald_sound::SPEED;

const CORNERS: usize = 4;
/// dB je Zehnerschritt im Schatten einer Ecke, im Freien wären es 10. Um mehrere Ecken bleibt nur Dumpfes
const SHADE: [f32; 3] = [5.0, 6.5, 8.5];

/// Gemerkter Weg um Ecken, vom Ohr zur Quelle
#[derive(Clone, Copy, Debug, Default)]
pub struct Route {
    at: [Vec3; CORNERS],
    n: usize,
    turn: u32,
    /// Anteil der Strahlen, die zuletzt direkt durchkamen
    seen: f32,
    begun: bool,
}
/// So kommt eine Quelle beim Hörer an, ohne die Abnahme mit der Entfernung
#[derive(Clone, Copy, Debug)]
pub struct Heard {
    /// Geradeaus: tief, mittel, hoch
    pub direct: [f32; 3],
    /// Um Ecken: Dämpfung, Länge, Richtung vom Ohr weg
    pub around: Option<([f32; 3], f32, Vec3)>,
    /// 0 = frei, 1 = ganz verdeckt
    pub hidden: f32,
}
impl Default for Heard {
    fn default() -> Self {
        Self { direct: [1.0; 3], around: None, hidden: 0.0 }
    }
}
#[derive(Clone, Copy)]
struct See<'a> {
    w: &'a World,
    h: Option<&'a Height>,
    /// Quelle, ihr eigener Körper und wie nah an ihr ein Hindernis nicht zählt
    src: Vec3,
    own: u32,
    near: f32,
    /// Wege, die von diesem Ohr aus verfolgt wurden
    chains: &'a [Chain],
}
impl See<'_> {
    fn free(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let l = d.length();
        if l < 0.02 {
            return true;
        }
        let near = if b == self.src { self.near } else { 0.02 };
        Acoustics::cast(self.w, self.h, a, d, l)
            .is_none_or(|x| x.dist > l - near || (self.own != 0 && x.entity == self.own))
    }
    /// Durch eine Ritze zwischen zwei Balken passt ein Strahl, aber kaum Schall: Auf einer von zwei Seiten muss Platz sein
    fn roomy(&self, a: Vec3, b: Vec3) -> bool {
        let d = (b - a).normalize_or(Vec3::Z);
        let x = d.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        [x, x.cross(d)].iter().all(|v| {
            [0.04, -0.04].iter().any(|k| {
                let o = *v * *k;
                let src = if b == self.src { b + o } else { self.src };
                See { src, ..*self }.free(a + o, b + o)
            })
        })
    }
}
impl Acoustics {
    /// `by`: ein anderer Spieler an diesem Bildschirm und sein Ohr, sonst der erste. `own`: Ding, von dem der Klang
    /// kommt (0 = keins), `size`: seine Größe
    pub fn hear(&self, w: &World, by: Option<(usize, Vec3)>, src: Vec3, own: u32, size: f32, r: &mut Route) -> Heard {
        let place = self.near(by.map_or(0, |b| b.0));
        let ear = by.map_or(place.ear, |b| b.1);
        let h = soil(w, ear);
        let see = See { w, h, src, own, near: size.clamp(0.35, 3.0), chains: &place.chains };
        r.turn = r.turn.wrapping_add(1);
        let mut rng = Rng(r.turn as u64);
        let mut some = || (rng.f() - 0.5) * size.clamp(0.4, 4.0);
        // Wer verdeckt war, wird durch eine Ritze nicht plötzlich hell
        let open = |s: See, to: Vec3| s.free(ear, to) && (r.seen > 0.99 || s.roomy(ear, to));
        let clear = open(see, src) as u8 as f32;
        let beside = src + Vec3::new(some(), some() * 0.6, some());
        let edge = open(See { src: beside, ..see }, beside) as u8 as f32;
        let now = clear * 0.7 + edge * 0.3;
        // An der Kante wird es nach und nach dumpf, nicht mit einem Schlag
        r.seen = if r.begun { r.seen + (now - r.seen) * 0.22 } else { clear };
        r.begun = true;
        let doors = passes(&self.portals, ear, src);
        if r.seen > 0.99 {
            r.n = 0;
            if doors[1] > 0.99 {
                return Heard::default();
            }
        }
        let wall = if r.seen < 0.99 { self.through(w, h, ear, src, own) } else { [1.0; 3] };
        let direct = [0, 1, 2].map(|i| (r.seen + (1.0 - r.seen) * wall[i]) * doors[i]);
        if r.seen < 0.99 || doors[1] < 0.99 {
            self.search(&see, ear, r);
        }
        let around = (r.n > 0).then(|| self.bent(ear, src, r)).filter(|a| a.0[0] > direct[0] * 0.3);
        Heard { direct, around, hidden: 1.0 - r.seen }
    }
    /// Durch die Wand: Massegesetz, die Dicke aus zwei Strahlen von beiden Seiten
    fn through(&self, w: &World, h: Option<&Height>, a: Vec3, b: Vec3, own: u32) -> [f32; 3] {
        let d = b - a;
        let l = d.length();
        let Some(x) = Self::cast(w, h, a, d, l).filter(|x| own == 0 || x.entity != own) else { return [1.0; 3] };
        let back = Self::cast(w, h, b, -d, l).map_or(0.0, |x| x.dist);
        let thick = (l - x.dist - back).clamp(0.03, 4.0);
        let model = w.get(x.entity).map(|e| e.model.as_str());
        let s = model.and_then(|m| self.known.get(m)).copied().unwrap_or(self.ground);
        let mass = self.surfaces.get(s as usize).density * thick;
        HZ.map(|hz| skald_sound::gain(-(20.0 * (mass * hz).log10() - 47.0).clamp(0.0, 80.0)))
    }
    /// Den gemerkten Weg prüfen und straffen oder einen neuen suchen
    fn search(&self, s: &See, ear: Vec3, r: &mut Route) {
        if r.n > 0 {
            let p = |i: usize| {
                if i == 0 {
                    ear
                } else if i <= r.n {
                    r.at[i - 1]
                } else {
                    s.src
                }
            };
            if (0..=r.n).all(|i| s.free(p(i), p(i + 1))) {
                self.tighten(s, ear, r);
                if r.turn % 4 != 0 {
                    return;
                }
            } else {
                r.n = 0;
            }
        }
        // Erst die Türen, dann die Wege der letzten Raumstrahlen
        let tries = if r.n > 0 { 1 } else { 4 };
        for k in 0..tries {
            let n = r.turn.wrapping_mul(4).wrapping_add(k);
            let new =
                if k & 1 == 0 && !self.portals.is_empty() { self.by_door(s, ear, n) } else { self.by_chain(s, n) };
            if let Some(mut new) = new {
                (new.turn, new.seen, new.begun) = (r.turn, r.seen, true);
                self.pull(s, ear, &mut new);
                let p = |i: usize| if i == 0 { ear } else { new.at[i - 1] };
                if !(0..new.n).all(|i| s.roomy(p(i), p(i + 1))) || !s.roomy(p(new.n), s.src) {
                    continue;
                }
                if r.n == 0 || self.bent(ear, s.src, &new).0[1] > self.bent(ear, s.src, r).0[1] * 1.05 {
                    *r = new;
                }
            }
        }
    }
    fn by_door(&self, s: &See, ear: Vec3, n: u32) -> Option<Route> {
        let p = self.portals[n as usize / 2 % self.portals.len()].point(n / 2 / self.portals.len() as u32);
        let mut r = Route::default();
        if !s.free(p, s.src) {
            return None;
        }
        if s.free(ear, p) {
            (r.at[0], r.n) = (p, 1);
            return Some(r);
        }
        // Die Tür selbst liegt um die Ecke
        let c = s.chains.get(n.wrapping_mul(7919) as usize % s.chains.len().max(1))?;
        let b = c.hits().first()?;
        let q = c.from.lerp(b.pos, 0.85);
        (s.free(ear, q) && s.free(q, p)).then(|| {
            (r.at[0], r.at[1], r.n) = (q, p, 2);
            r
        })
    }
    fn by_chain(&self, s: &See, n: u32) -> Option<Route> {
        let c = s.chains.get(n.wrapping_mul(2654435761) as usize % s.chains.len().max(1))?;
        let mut r = Route::default();
        let mut from = c.from;
        for (k, b) in c.hits().iter().take(CORNERS).enumerate() {
            let p =
                from.lerp(b.pos, 0.4 + 0.55 * ((n.wrapping_mul(31).wrapping_add(k as u32 * 17) % 64) as f32 / 63.0));
            (r.at[k], r.n) = (p, k + 1);
            if s.free(p, s.src) {
                return Some(r);
            }
            r.at[k] = b.pos + b.normal * 0.25;
            from = b.pos;
        }
        None
    }
    /// Überflüssige Ecken weglassen, dann jede Ecke so nah wie möglich an die gerade Linie ziehen
    fn pull(&self, s: &See, ear: Vec3, r: &mut Route) {
        let mut i = 0;
        while i < r.n && r.n > 1 {
            let a = if i == 0 { ear } else { r.at[i - 1] };
            let b = if i + 1 < r.n { r.at[i + 1] } else { s.src };
            if s.free(a, b) {
                r.at.copy_within(i + 1..r.n, i);
                r.n -= 1;
            } else {
                i += 1;
            }
        }
        for _ in 0..3 {
            (0..r.n).for_each(|i| self.shorten(s, ear, r, i, 0.5));
        }
    }
    fn tighten(&self, s: &See, ear: Vec3, r: &mut Route) {
        let i = r.turn as usize % r.n;
        self.shorten(s, ear, r, i, if r.turn & 8 == 0 { 0.4 } else { 0.1 });
    }
    fn shorten(&self, s: &See, ear: Vec3, r: &mut Route, i: usize, by: f32) {
        let a = if i == 0 { ear } else { r.at[i - 1] };
        let b = if i + 1 < r.n { r.at[i + 1] } else { s.src };
        let (p, d) = (r.at[i], b - a);
        let line = a + d * ((p - a).dot(d) / d.length_squared().max(1e-4)).clamp(0.05, 0.95);
        let q = p.lerp(line, by);
        if s.free(a, q) && s.free(q, b) {
            r.at[i] = q;
        }
    }
    /// Beugung nach Maekawa: Je größer der Umweg gegen die Wellenlänge, desto leiser
    fn bent(&self, ear: Vec3, src: Vec3, r: &Route) -> ([f32; 3], f32, Vec3) {
        let mut loss = [0.0f32; 3];
        let (mut way, mut a) = (0.0, ear);
        let mut gain = [1.0; 3];
        for i in 0..=r.n {
            let b = if i < r.n { r.at[i] } else { src };
            way += a.distance(b);
            let doors = passes(&self.portals, a, b);
            (0..3).for_each(|k| gain[k] *= doors[k]);
            if i < r.n {
                let c = if i + 1 < r.n { r.at[i + 1] } else { src };
                let more = a.distance(b) + b.distance(c) - a.distance(c);
                // In Gängen füllen Wände den Schatten auf, deshalb weniger als an einer Mauer im Freien
                (0..3).for_each(|k| loss[k] += (SHADE[k] * (1.0 + 40.0 * more * HZ[k] / SPEED).log10()).min(28.0));
            }
            a = b;
        }
        let g = [0, 1, 2].map(|k| skald_sound::gain(-loss[k]) * gain[k]);
        (g, way.min(FAR * 4.0), (r.at[0] - ear).normalize_or(Vec3::Y))
    }
}
