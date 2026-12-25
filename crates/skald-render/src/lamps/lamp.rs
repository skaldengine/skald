//! Eine Lampe, wie das Spiel sie jedes Bild beschreibt.
use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Point,
    /// Kegel, nach innen heller
    Spot,
    /// Leuchtende Fläche: Fenster, Schild, Deckenplatte
    Rect,
    Disc,
    /// Röhre quer zur Richtung
    Tube,
    /// Die leuchtenden Teile eines Modells
    Mesh,
}

pub const KEYED: u16 = 1 << 11;

#[derive(Clone, Debug)]
pub struct Lamp {
    /// Bleibt von Bild zu Bild gleich: Daran erkennt der Renderer sie wieder
    pub id: u64,
    pub shape: Shape,
    pub pos: Vec3,
    /// Wohin sie leuchtet, und ihre Breite. Beide Einheitsvektoren, senkrecht zueinander
    pub dir: Vec3,
    pub side: Vec3,
    /// Lichtstärke in Richtung `dir`: Beleuchtung in einem Meter Abstand
    pub color: Vec3,
    pub radius: f32,
    pub range: f32,
    /// Innere und äußere Kante des Kegels in Grad von der Mitte. `None`: nach allen Seiten
    pub cone: Option<[f32; 2]>,
    /// Breite und Höhe der Fläche, Durchmesser oder Länge in Metern
    pub size: [f32; 2],
    /// Name eines Bildes oder Profils aus `lights/`, leer = keins
    pub picture: String,
    /// Welche Dinge sie beleuchtet, ein Bit je Kanal
    pub channels: u16,
    pub both: bool,
    pub shadow: bool,
    pub visible: bool,
    /// So nah an der Quelle wirft nichts Schatten
    pub gap: f32,
    /// Stärke im Nebel
    pub fog: f32,
    /// Bei [`Shape::Mesh`]: Netz, Lage und Helligkeit seiner leuchtenden Teile
    pub mesh: Option<(u32, Mat4)>,
}
impl Default for Lamp {
    fn default() -> Self {
        Self {
            id: 0,
            shape: Shape::Point,
            pos: Vec3::ZERO,
            dir: Vec3::NEG_Y,
            side: Vec3::X,
            color: Vec3::ONE,
            radius: 0.15,
            range: 18.0,
            cone: None,
            size: [1.0; 2],
            picture: String::new(),
            channels: u8::MAX as u16,
            both: false,
            shadow: true,
            visible: false,
            gap: 0.0,
            fog: 1.0,
            mesh: None,
        }
    }
}
