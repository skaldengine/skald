//! `body = …` an einem Ding: was es für die Physik ist und wie groß.
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BodyKind {
    /// Steht fest. Wird es bewegt, nimmt es mit, wer darauf steht
    #[default]
    Solid,
    /// Läuft und springt nach den Wünschen eines Skripts
    Mover,
    /// Fällt, rollt, wird gestoßen
    Loose,
    /// Hält niemanden auf, meldet aber, wer hineingeht
    Trigger,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BodyShape {
    #[default]
    Box,
    /// Durchmesser ist die Breite
    Circle,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BodyDesc {
    pub kind: BodyKind,
    pub shape: BodyShape,
    /// Breite und Höhe in Metern
    pub size: [f32; 2],
    /// Mitte neben dem Ort des Dings. Ohne Angabe steht es mit der Unterkante dort
    pub offset: Option<[f32; 2]>,
    /// Fest: trägt nur, wer von oben kommt
    pub one_way: bool,
    /// Wirft Schatten im Licht der Lampen
    pub shadow: bool,
    /// Anteil der Schwere der Szene
    pub gravity: f32,
    /// Lose: Masse in kg, 0 = nach Größe
    pub mass: f32,
    pub bounce: f32,
    pub friction: f32,
    /// Lose: darf sich drehen
    pub spin: bool,
    /// Lose: Widerstand der Luft
    pub drag: f32,
    /// Lose: Auftrieb in Wasser. 1 schwebt, 2 schwimmt halb eingetaucht, 0 geht unter wie ein Stein
    pub buoyancy: f32,
    /// Läufer: so weit schiebt ihn eine Ecke zur Seite
    pub corner: f32,
    /// Läufer: so hohe Stufen nimmt er im Gehen
    pub step: f32,
    /// Läufer: so stark schieben sie einander auseinander, 0 = gar nicht
    pub apart: f32,
    /// Läufer: mit dieser Kraft schiebt er lose Körper vor sich her, in Newton. 0 = sie halten ihn auf wie eine Wand
    pub push: f32,
    /// Auslöser: nur Dinge mit diesem Merkmal, leer = alle Läufer
    pub only: String,
}
impl Default for BodyDesc {
    fn default() -> Self {
        Self {
            kind: BodyKind::Solid,
            shape: BodyShape::Box,
            size: [1.0; 2],
            offset: None,
            one_way: false,
            shadow: false,
            gravity: 1.0,
            mass: 0.0,
            bounce: 0.1,
            friction: 0.6,
            spin: true,
            drag: 0.1,
            buoyancy: 1.6,
            corner: 0.2,
            step: 0.0,
            apart: 0.0,
            push: 200.0,
            only: String::new(),
        }
    }
}
impl BodyDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(self.size.iter().all(|s| *s > 0.0), "body.size has to be larger than 0");
        ensure!(!self.one_way || self.kind == BodyKind::Solid, "body.one_way only works with kind = \"solid\"");
        ensure!(self.only.is_empty() || self.kind == BodyKind::Trigger, "body.only only works with kind = \"trigger\"");
        ensure!(self.push >= 0.0, "body.push is a force in newtons and cannot be below 0");
        ensure!(self.kind != BodyKind::Mover || self.shape == BodyShape::Box, "a mover is always a box, remove shape");
        Ok(())
    }
    pub fn half(&self, scale: Vec2) -> Vec2 {
        Vec2::from(self.size) * 0.5 * scale.abs()
    }
    pub fn mid(&self, scale: Vec2) -> Vec2 {
        Vec2::from(self.offset.unwrap_or([0.0, self.size[1] * 0.5])) * scale.abs()
    }
    /// Umriss um seine Mitte, gedreht
    pub fn outline(&self, scale: Vec2, angle: f32) -> Vec<Vec2> {
        let (h, r) = (self.half(scale), Vec2::from_angle(angle));
        match self.shape {
            BodyShape::Box => {
                [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|c| r.rotate(Vec2::from(c) * h)).to_vec()
            }
            BodyShape::Circle => {
                (0..16).map(|i| Vec2::from_angle(i as f32 / 16.0 * std::f32::consts::TAU) * h.x).collect()
            }
        }
    }
}

/// `[[link]]`: hält zwei Dinge zusammen, oder eins an einer Stelle der Welt
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct JointDesc {
    pub kind: JointKind,
    /// Namen. Ohne `b` hängt `a` an der Stelle `at` der Welt
    pub a: String,
    pub b: String,
    /// Wo es bei `a` und bei `b` angreift, neben ihrem Ort. Ohne `b` ist `at` eine Stelle der Welt
    pub at_a: [f32; 2],
    pub at_b: [f32; 2],
    pub at: Option<[f32; 2]>,
    /// Seil: Länge. Feder: Länge in Ruhe. Ohne Angabe der Abstand am Anfang
    pub length: Option<f32>,
    /// Feder: Kraft je Meter und Dämpfung
    pub stiffness: f32,
    pub damping: f32,
    /// Scharnier: Grenzen in Grad. Schiene: in Metern
    pub limits: Option<[f32; 2]>,
    /// Schiene: ihre Richtung
    pub axis: [f32; 2],
    /// Antrieb: Grad oder Meter je Sekunde
    pub motor: f32,
    pub force: f32,
    /// Dieses Bild wiederholt sich zwischen beiden Enden, etwa eine Kette
    pub sprite: String,
    pub layer: String,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JointKind {
    #[default]
    Hinge,
    Rope,
    Spring,
    Weld,
    Slide,
}
impl Default for JointDesc {
    fn default() -> Self {
        Self {
            kind: JointKind::Hinge,
            a: String::new(),
            b: String::new(),
            at_a: [0.0; 2],
            at_b: [0.0; 2],
            at: None,
            length: None,
            stiffness: 60.0,
            damping: 4.0,
            limits: None,
            axis: [1.0, 0.0],
            motor: 0.0,
            force: 1000.0,
            sprite: String::new(),
            layer: String::new(),
        }
    }
}
impl JointDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(!self.a.is_empty(), "[[link]] needs a, the name of a loose body");
        ensure!(self.b.is_empty() != self.at.is_none(), "[[link]] needs either b, a name, or at, a point in the world");
        ensure!(self.kind != JointKind::Slide || Vec2::from(self.axis).length() > 1e-4, "[[link]] axis has no length");
        Ok(())
    }
}
