//! Gangarten: Takt, Anteil am Boden und Phase jedes Beins, aus dem Tempo. Zahlen nach Hildebrand (Phasen) und
//! Alexander (Schrittlänge über der Froude-Zahl). Beim Wechsel wandern die Phasen, kein Bein springt.
use super::{desc::Kind, plan::Plan};
use crate::anim::math::{damp, mix};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    Walk,
    /// Schneller Pass- oder Töltschritt, kurz vor dem Trab
    Amble,
    Trot,
    Canter,
    Gallop,
}
impl Pace {
    pub fn name(self) -> &'static str {
        match self {
            Pace::Walk => "walk",
            Pace::Amble => "amble",
            Pace::Trot => "trot",
            Pace::Canter => "canter",
            Pace::Gallop => "gallop",
        }
    }
}
/// Phasen (vorne links, vorne rechts, hinten links, hinten rechts) und Anteil am Boden
struct Table {
    at: [f32; 4],
    duty: f32,
}
fn table(kind: Kind, p: Pace) -> Table {
    let t = |at, duty| Table { at, duty };
    match (p, kind) {
        // Schritt: hinten, dann vorne auf derselben Seite, immer drei Beine am Boden
        (Pace::Walk, Kind::Cat) => t([0.20, 0.70, 0.0, 0.5], 0.66),
        (Pace::Walk, _) => t([0.25, 0.75, 0.0, 0.5], 0.64),
        (Pace::Amble, Kind::Cat) => t([0.12, 0.62, 0.0, 0.5], 0.55),
        (Pace::Amble, _) => t([0.30, 0.80, 0.0, 0.5], 0.54),
        // Trab: die Schrägen zusammen
        (Pace::Trot, _) => t([0.5, 0.0, 0.0, 0.5], 0.42),
        // Rechtskanter, drei Schläge: hinten links, die Schräge, vorne rechts
        (Pace::Canter, _) => t([0.36, 0.64, 0.0, 0.30], 0.36),
        // Pferde galoppieren parallel, Hunde und Katzen über Kreuz
        (Pace::Gallop, Kind::Horse) => t([0.50, 0.64, 0.0, 0.14], 0.24),
        (Pace::Gallop, _) => t([0.62, 0.50, 0.0, 0.12], 0.22),
    }
}

/// Der laufende Takt
#[derive(Clone, Debug)]
pub struct Beat {
    pub pace: Pace,
    pub phase: f32,
    /// Sekunden je Doppelschritt
    pub cycle: f32,
    pub duty: f32,
    /// Phase jedes Beins gegenüber dem Takt
    pub off: Vec<f32>,
    /// 0 = Gehen, 1 = Rennen: geglättet
    pub run: f32,
    /// 0..1, wie sehr es Kanter oder Galopp ist
    pub bound: f32,
    /// Läuft es überhaupt?
    pub goes: bool,
    /// Links- statt Rechtskanter: Das innere Vorderbein greift zuletzt und am weitesten voraus
    pub left: bool,
    /// So lange dreht es sich schon gegen seine Hand, Sekunden
    wrong: f32,
}
impl Default for Beat {
    fn default() -> Self {
        Self {
            pace: Pace::Walk,
            phase: 0.0,
            cycle: 1.0,
            duty: 0.64,
            off: vec![],
            run: 0.0,
            bound: 0.0,
            goes: false,
            left: false,
            wrong: 0.0,
        }
    }
}
fn wrap1(x: f32) -> f32 {
    (x + 0.5).rem_euclid(1.0) - 0.5
}

impl Beat {
    /// Auf welcher Hand es galoppiert: auf der, zu der es sich dreht. Aus dem Trab springt es gleich richtig an, im
    /// Galopp wechselt es erst, wenn der Bogen bleibt. `spin`: Grad je Sekunde, links positiv
    fn hand(&mut self, spin: f32, dt: f32) {
        let fits = (spin > 0.0) == self.left;
        self.wrong = if fits || spin.abs() < 14.0 { 0.0 } else { self.wrong + dt };
        let fast = matches!(self.pace, Pace::Canter | Pace::Gallop);
        if !fits && (self.wrong > 0.4 || !fast && spin.abs() > 5.0) {
            (self.left, self.wrong) = (!self.left, 0.0);
        }
    }
    /// `speed`: m/s des schnellsten Fußes bei Größe 1, also mit Drehung auf der Stelle. `spin`: Drehung, Grad je
    /// Sekunde. `size`: Größe der Figur
    pub fn step(&mut self, p: &Plan, speed: f32, spin: f32, size: f32, dt: f32) {
        // Kleine Tiere derselben Bauart takten schneller: Zeit geht mit der Wurzel der Größe
        let slow = size.max(0.05).sqrt();
        let v = speed / slow;
        self.goes = if self.goes { v > 0.10 * p.h.sqrt() } else { v > 0.16 * p.h.sqrt() };
        self.pace = self.choose(p, v);
        self.hand(spin, dt);
        let many = p.legs.len() != 4;
        let t = if many { swarm(p, v / (9.81 * p.h).sqrt()) } else { None };
        let (want, duty) = t.unwrap_or_else(|| {
            let mut t = table(p.kind, self.pace);
            if self.left && matches!(self.pace, Pace::Canter | Pace::Gallop) {
                t.at = [t.at[1], t.at[0], t.at[3], t.at[2]];
            }
            // Innerhalb einer Gangart: je schneller, desto kürzer am Boden
            let q = v / p.paces[1];
            (t.at.to_vec(), if self.pace == Pace::Walk { t.duty + 0.06 * (1.0 - (q * 3.0).min(1.0)) } else { t.duty })
        });
        // Schrittlänge in Beinlängen: 2.4 · Fr^0.34
        let u = v / (9.81 * p.h).sqrt();
        let long = (2.4 * (u * u).max(1e-4).powf(0.34)).max(0.62) * stretch(p.kind);
        let most = 1.5 * p.h.sqrt() / 0.87;
        let cycle = (long * p.h / v.max(0.05)).clamp(0.30 * p.h.sqrt(), most) * slow;
        // Länger als das Bein reicht, bleibt kein Fuß stehen: der Rest wird Flug
        let duty = duty.min(2.0 * p.sweep * p.h / (v.max(0.05) * cycle / slow));
        if self.off.len() != want.len() {
            (self.off, self.cycle, self.duty) = (want.clone(), cycle, duty);
        }
        self.cycle += (cycle - self.cycle) * damp(5.0, dt);
        self.duty += (duty - self.duty) * damp(6.0, dt);
        let fast = matches!(self.pace, Pace::Canter | Pace::Gallop) as u32 as f32;
        self.bound += (if many { 0.0 } else { fast } - self.bound) * damp(4.5, dt);
        let run = ((v - p.paces[0] * 0.85) / (p.paces[2] - p.paces[0])).clamp(0.0, 1.0);
        self.run += (run - self.run) * damp(4.0, dt);
        if !self.goes {
            return;
        }
        self.phase = (self.phase + dt / self.cycle).fract();
        // Phasen wandern langsamer als der Takt, dadurch läuft kein Bein rückwärts
        let most = 0.45 * dt / self.cycle;
        for (o, w) in self.off.iter_mut().zip(&want) {
            *o = (*o + wrap1(w - *o).clamp(-most, most)).rem_euclid(1.0);
        }
    }
    /// Gangart mit etwas Spielraum, damit sie an der Grenze nicht hin und her springt
    fn choose(&self, p: &Plan, v: f32) -> Pace {
        let [trot, canter, gallop] = p.paces;
        let amble = trot * 0.8;
        let list = [(Pace::Gallop, gallop), (Pace::Canter, canter), (Pace::Trot, trot), (Pace::Amble, amble)];
        let now = |x: Pace| list.iter().position(|l| l.0 == x).unwrap_or(4);
        for (k, (pace, at)) in list.into_iter().enumerate() {
            let hold = if now(self.pace) <= k { 0.92 } else { 1.0 };
            if v > at * hold {
                return pace;
            }
        }
        Pace::Walk
    }
    pub fn leg(&self, k: usize) -> f32 {
        (self.phase - self.off[k]).rem_euclid(1.0)
    }
    /// So hoch schwingt ein Fuß, in Beinlängen
    pub fn lift(&self, p: &Plan) -> f32 {
        let (walk, run) = match p.kind {
            Kind::Horse => (0.10, 0.26),
            Kind::Insect => (0.45, 0.35),
            Kind::Bird => (0.22, 0.30),
            _ => (0.10, 0.22),
        };
        mix(walk, run, self.run)
    }
}
fn stretch(k: Kind) -> f32 {
    match k {
        Kind::Horse => 0.94,
        Kind::Cat => 1.08,
        Kind::Insect => 0.8,
        Kind::Bird => 0.95,
        Kind::Dog => 1.0,
    }
}
/// Zwei, sechs, acht und mehr Beine: Langsam läuft eine Welle von hinten nach vorne, schnell wechseln sich zwei
/// Gruppen ab. `None` bei vier Beinen
fn swarm(p: &Plan, u: f32) -> Option<(Vec<f32>, f32)> {
    let fast = (u * 1.4).clamp(0.0, 1.0);
    let lag = mix(1.0 / p.rows.max(1) as f32, 0.5, fast.sqrt());
    let at = p.legs.iter().map(|l| (0.5 * l.right as u32 as f32 + (p.rows - 1 - l.row) as f32 * lag).fract()).collect();
    Some((at, if p.rows == 1 { mix(0.62, 0.36, fast) } else { mix(0.74, 0.5, fast) }))
}
