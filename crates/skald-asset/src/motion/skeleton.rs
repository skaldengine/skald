//! Skelette für Bewegungen. In Ruhe ist jeder Knochen unverdreht, wie in allen Modellen der Engine.
use super::BonePose;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Knochen: Eltern stehen vor ihren Kindern
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Skeleton {
    pub names: Vec<String>,
    pub parent: Vec<i32>,
    /// Lage zum Elternknochen in Ruhe, bei der Wurzel über dem Boden
    pub offset: Vec<Vec3>,
}

/// Plätze der Knochen im menschlichen Skelett, links und rechts abwechselnd als [links, rechts]
pub struct Human;
impl Human {
    pub const HIPS: usize = 0;
    pub const SPINE: usize = 1;
    pub const CHEST: usize = 2;
    pub const NECK: usize = 3;
    pub const HEAD: usize = 4;
    pub const CLAV: [usize; 2] = [5, 14];
    pub const ARM: [usize; 2] = [6, 15];
    pub const FORE: [usize; 2] = [7, 16];
    pub const HAND: [usize; 2] = [8, 17];
    pub const FINGERS: [usize; 2] = [9, 18];
    pub const LEG: [usize; 2] = [10, 19];
    pub const SHIN: [usize; 2] = [11, 20];
    pub const FOOT: [usize; 2] = [12, 21];
    pub const TOE: [usize; 2] = [13, 22];
    pub const COUNT: usize = 23;
    /// Höhe der Hüfte in Ruhe. Alle Bewegungen gelten für diese Größe, Figuren rechnen sie auf sich um.
    pub const HIP: f32 = 0.96;
}
/// Rumpf und linke Seite, die rechte ist ihr Spiegelbild
const BODY: [(&str, i32, [f32; 3]); 5] = [
    ("hips", -1, [0.0, Human::HIP, 0.0]),
    ("spine", 0, [0.0, 0.12, 0.01]),
    ("chest", 1, [0.0, 0.18, 0.01]),
    ("neck", 2, [0.0, 0.24, 0.005]),
    ("head", 3, [0.0, 0.085, -0.015]),
];
const SIDE: [(&str, i32, [f32; 3]); 9] = [
    ("clav", 2, [-0.03, 0.18, -0.01]),
    ("arm", 5, [-0.155, 0.015, 0.01]),
    ("fore", 6, [-0.174, -0.232, 0.0]),
    ("hand", 7, [-0.159, -0.212, 0.0]),
    ("fingers", 8, [-0.064, -0.065, 0.0]),
    ("leg", 0, [-0.095, -0.03, 0.0]),
    ("shin", 10, [-0.005, -0.43, -0.005]),
    ("foot", 11, [-0.005, -0.415, 0.025]),
    ("toe", 12, [-0.005, -0.055, -0.14]),
];

impl Skeleton {
    /// Der Mensch, auf den jede Aufnahme übertragen wird: 1,80 m groß, Arme schräg nach unten, Daumen vorne
    pub fn human() -> Self {
        let mut s = Self { names: vec![], parent: vec![], offset: vec![] };
        let mut add = |n: String, p: i32, o: [f32; 3]| {
            s.names.push(n);
            s.parent.push(p);
            s.offset.push(o.into());
        };
        BODY.iter().for_each(|b| add(b.0.into(), b.1, b.2));
        for (k, side) in ["l", "r"].iter().enumerate() {
            for (n, p, o) in SIDE {
                let own = p > 4;
                let flip = if k == 0 { 1.0 } else { -1.0 };
                add(format!("{n}_{side}"), if own { p + 9 * k as i32 } else { p }, [o[0] * flip, o[1], o[2]]);
            }
        }
        s
    }
    pub fn len(&self) -> usize {
        self.names.len()
    }
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
    pub fn find(&self, n: &str) -> Option<usize> {
        self.names.iter().position(|x| x == n)
    }
    /// Drehung und Ort jedes Knochens, von der Wurzel aus gerechnet
    pub fn places(&self, p: &BonePose, out: &mut Vec<(Quat, Vec3)>) {
        out.clear();
        for i in 0..self.len() {
            let g = match self.parent[i] {
                q if q < 0 => (p.rot[i], p.root),
                q => {
                    let (r, t) = out[q as usize];
                    (r * p.rot[i], t + r * self.offset[i])
                }
            };
            out.push(g);
        }
    }
    /// Lage aller Knochen in Ruhe
    pub fn rest(&self) -> Vec<Vec3> {
        let mut out: Vec<Vec3> = vec![];
        for i in 0..self.len() {
            out.push(self.offset[i] + if self.parent[i] < 0 { Vec3::ZERO } else { out[self.parent[i] as usize] });
        }
        out
    }
    /// Größter Abstand jedes Knochens zu einem Knochen, der an ihm hängt: so weit wirkt ein Fehler seiner Drehung
    pub fn lever(&self) -> Vec<f32> {
        let rest = self.rest();
        let mut l = vec![0.08f32; self.len()];
        for i in 0..self.len() {
            let mut p = self.parent[i];
            while p >= 0 {
                l[p as usize] = l[p as usize].max(rest[i].distance(rest[p as usize]) + 0.08);
                p = self.parent[p as usize];
            }
        }
        l
    }
    /// Gegenstück auf der anderen Seite, für gespiegelte Bewegungen
    pub fn mirror(&self) -> Vec<usize> {
        let other = |n: &str| match (n.strip_suffix("_l"), n.strip_suffix("_r")) {
            (Some(b), _) => self.find(&format!("{b}_r")),
            (_, Some(b)) => self.find(&format!("{b}_l")),
            _ => None,
        };
        (0..self.len()).map(|i| other(&self.names[i]).unwrap_or(i)).collect()
    }
}
