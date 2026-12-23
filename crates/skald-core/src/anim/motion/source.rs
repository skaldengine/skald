//! Die Schnittstelle für alles, was eine Figur bewegt: Bewegungssuche, Mischräume, Klettern, Schwimmen, Reiten.
use super::{BoneClip, Reach, moves::Facts};
use glam::{Vec2, Vec3};
use skald_asset::motion::{BonePose, Spot};

/// Was ein Skript von der Figur will, in der Welt
#[derive(Clone, Copy, Debug, Default)]
pub struct Go {
    /// Gewünschte Geschwindigkeit
    pub want: Vec3,
    /// Beschleunigung dorthin, m/s²
    pub accel: f32,
    /// Blickrichtung, zu der sie sich gerade dreht, in Grad
    pub face: Option<f32>,
    /// Fallen und steigen, m/s
    pub up: f32,
}
/// Dasselbe, wie es eine Quelle braucht: aus Sicht der Figur (vorne −z), Längen bezogen auf 1,80 m, Winkel im Bogenmaß
#[derive(Clone, Copy, Debug, Default)]
pub struct Drive {
    pub dt: f32,
    /// Wirkliche und gewünschte Geschwindigkeit
    pub vel: Vec3,
    pub want: Vec3,
    pub accel: f32,
    /// Drehung, die noch fehlt, und wie schnell sie sich gerade dreht
    pub face: f32,
    pub turn: f32,
    pub grounded: bool,
    /// Fallen und steigen, und wie steil es in ihrer Richtung hinaufgeht, Grad
    pub up: f32,
    pub slope: f32,
    /// So viel schneller folgen die Schritte aufeinander: 0.3 = um drei Zehntel, und um so viel kürzer sind sie
    pub brisk: f32,
    /// Wohin gezielt wird, Grad nach rechts und oben
    pub aim: Vec2,
    /// So weit ist die gezeigte Figur gerade von ihrem Platz entfernt
    pub drift: Spot,
}
/// Ein Fuß in der Aufnahme
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoleState {
    pub down: bool,
    /// In der Luft: Anteil des Schwungs, der vorbei ist, und Sekunden bis zum Aufsetzen
    pub air: f32,
    pub left: f32,
    /// Ort des Ballens beim Aufsetzen, gesehen von der jetzigen Stelle der Figur
    pub land: Vec3,
}
/// Arm oder Bein, das an eine Stelle der Welt soll
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limb {
    Hand(usize),
    Foot(usize),
}
/// Welches Stück welcher Aufnahme in diesem Bild lief, Sekunden ab ihrem Anfang. Über das Ende einer Runde: `from > to`
pub struct Playing<'a> {
    pub clip: &'a BoneClip,
    pub from: f32,
    pub to: f32,
}
/// Zum Ansehen: was gerade läuft und wohin die Quelle will
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub state: String,
    pub take: String,
    pub t: f32,
    pub cost: f32,
    /// Wege aus Sicht der Figur: gewünscht und in der Aufnahme
    pub want: Vec<Spot>,
    pub have: Vec<Spot>,
}

/// Abschrift einer Quelle, um später hierher zurückzukehren
pub trait Twin {
    fn twin(&self) -> Box<dyn PoseSource>;
}
impl<T: PoseSource + Clone + 'static> Twin for T {
    fn twin(&self) -> Box<dyn PoseSource> {
        Box::new(self.clone())
    }
}
impl Clone for Box<dyn PoseSource> {
    fn clone(&self) -> Self {
        (**self).twin()
    }
}

/// Liefert die Grundbewegung einer Figur. Darüber liegen Aktionen, Ebenen, Blick und Treffer.
///
/// Reihenfolge je Bild: `step`, dann `pose` und der Rest. Zeit und Zufall kommen nur aus `Drive`.
pub trait PoseSource: Send + Sync + Twin {
    /// Ein Bild weiter. Rückgabe: der Weg, den die Bewegung dabei selbst zurücklegt.
    fn step(&mut self, d: &Drive) -> Spot;
    /// Haltung für das menschliche Skelett (`Skeleton::human`) oder das der Figur, wenn sie kein Mensch ist
    fn pose(&self, out: &mut BonePose);
    /// Springt die Haltung in diesem Bild? Dann gleicht die Figur den Sprung in so vielen Sekunden aus.
    fn cut(&self) -> Option<f32> {
        None
    }
    /// Füße auf dem Boden. `None`: kein Boden, die Beine folgen allein der Haltung.
    fn feet(&self) -> Option<[SoleState; 2]> {
        None
    }
    /// Hände und Füße, die an festen Stellen der Welt sein sollen: Griffe, Sprossen, Zügel
    fn goals(&self) -> &[(Limb, Reach)] {
        &[]
    }
    /// Darf die gezeigte Figur kurz neben ihrem Platz sein, damit die Füße nicht rutschen?
    fn may_drift(&self) -> bool {
        false
    }
    /// Wie fest die linke Hand mit an der Waffe ist, 0..1
    fn grip(&self) -> f32 {
        0.0
    }
    /// Überlässt die Figur ihrer Grundhaltung und dem errechneten Gang, als gäbe es diese Quelle nicht
    fn resting(&self) -> bool {
        false
    }
    /// Ist eine einmalige Bewegung zu Ende?
    fn done(&self) -> bool {
        false
    }
    /// Zahlen dieses Bildes, vor `step`. Nur Mischräume brauchen sie
    fn aim_at(&mut self, _f: &Facts) {}
    /// Zustand wechseln. `false`: den gibt es hier nicht.
    fn enter(&mut self, _state: &str) -> bool {
        false
    }
    /// Zahl für Bedingungen und Mischräume. `false`: die gibt es hier nicht.
    fn set(&mut self, _name: &str, _v: f32) -> bool {
        false
    }
    /// Was über der Haltung liegt, auch über der Grundhaltung. `spare`: Platz zum Rechnen
    fn over(&self, _out: &mut BonePose, _spare: &mut BonePose) {}
    /// Stelle im Schritt: 0 = links setzt auf, ½ = rechts
    fn phase(&self) -> Option<f32> {
        None
    }
    fn set_phase(&mut self, _p: f32) {}
    /// Neu begonnen: Bis eben lief `a`, dann `b`, dazwischen lag der Weg `way`
    fn pick_up(&mut self, _a: &BonePose, _b: &BonePose, _way: Spot, _dt: f32) {}
    fn playing(&self) -> Option<Playing<'_>> {
        None
    }
    /// Steht die Haltung allein durch `playing` und die Geschwindigkeit fest? Nur dann teilen ferne Figuren sie sich
    fn alone(&self) -> bool {
        false
    }
    /// Marken, die in diesem Bild vorbeikamen
    fn fired(&mut self, _out: &mut Vec<String>) {}
    fn report(&self) -> Report {
        Report::default()
    }
    /// Alle Zustände und Wege mit den Zahlen von jetzt
    fn graph(&self) -> Option<serde_json::Value> {
        None
    }
    /// Warum diese Haltung
    fn explain(&self) -> serde_json::Value {
        let r = self.report();
        serde_json::json!({ "motion": r.take, "at": (f64::from(r.t) * 100.0).round() / 100.0 })
    }
}
