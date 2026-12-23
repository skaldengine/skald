//! `[[joint]]`: zwei Dinge beweglich verbinden, oder ein Ding mit der Welt.
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub const KINDS: [&str; 6] = ["hinge", "slider", "ball", "fixed", "spring", "rope"];

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct JointDesc {
    pub name: String,
    /// "hinge", "slider", "ball", "fixed", "spring", "rope"
    pub kind: String,
    /// Das Ding, das sich bewegt: sein Name oder `name/knochen`
    pub a: String,
    /// Woran es hängt, leer = an der Welt
    pub b: String,
    /// Drehpunkt in den Achsen von `a`, Meter
    pub at: Vec3,
    /// Bei Feder und Seil: das andere Ende in den Achsen von `b`, ohne `b` in der Welt
    pub to: Option<Vec3>,
    /// Achse von Scharnier und Schiene in den Achsen von `a`
    pub axis: Vec3,
    /// Bereich: Grad beim Scharnier, Meter bei der Schiene, Verdrehung bei der Kugel
    pub limit: Option<[f32; 2]>,
    /// Kugel: so weit darf sie kippen, Grad
    pub swing: Option<f32>,
    /// Länge von Seil und Feder, ohne Angabe der Abstand beim Aufstellen
    pub length: Option<f32>,
    /// Motor: Ziel in Grad oder Metern
    pub target: Option<f32>,
    /// Motor: Geschwindigkeit in Grad/s oder m/s
    pub speed: Option<f32>,
    pub stiffness: f32,
    pub damping: f32,
    /// Stärker zieht der Motor nicht, Nm oder N. 0 = unbegrenzt
    pub force: f32,
    /// Reibung im Gelenk, Nm oder N
    pub friction: f32,
    /// Reißt bei dieser Kraft in N, 0 = nie
    pub strength: f32,
    /// Stoßen die beiden Dinge weiterhin zusammen?
    pub contacts: bool,
}
impl Default for JointDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            kind: "ball".into(),
            a: String::new(),
            b: String::new(),
            at: Vec3::ZERO,
            to: None,
            axis: Vec3::Y,
            limit: None,
            swing: None,
            length: None,
            target: None,
            speed: None,
            stiffness: 60.0,
            damping: 8.0,
            force: 0.0,
            friction: 0.0,
            strength: 0.0,
            contacts: false,
        }
    }
}
impl JointDesc {
    pub fn check(&self) -> Result<()> {
        let n = if self.name.is_empty() { &self.a } else { &self.name };
        ensure!(KINDS.contains(&&self.kind[..]), "joint '{n}': unknown kind '{}'. Allowed: {KINDS:?}", self.kind);
        ensure!(self.axis.length() > 1e-3, "joint '{n}': axis must not be zero");
        ensure!(
            self.limit.is_none_or(|l| l[0] <= l[1]),
            "joint '{n}': limit is [smallest, largest], the first number must not exceed the second"
        );
        ensure!(
            self.to.is_none() || matches!(&self.kind[..], "spring" | "rope"),
            "joint '{n}': 'to' only works for spring and rope, a {} turns around 'at'",
            self.kind
        );
        ensure!(
            self.to.is_some() || !self.b.is_empty() || !matches!(&self.kind[..], "spring" | "rope"),
            "joint '{n}': a {} needs its other end, give it 'to' or 'b'",
            self.kind
        );
        Ok(())
    }
}
