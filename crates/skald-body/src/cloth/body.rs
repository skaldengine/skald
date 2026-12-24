//! Der Körper unter dem Stoff: Kegel mit runden Enden, die sich zwischen zwei Bildern mitbewegen.
use glam::{Vec3, Vec3A};

/// Körperteil von `a` bis `b` mit eigener Dicke an beiden Enden
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cone {
    pub a: Vec3,
    pub b: Vec3,
    pub ra: f32,
    pub rb: f32,
    /// Hängt außen am Stoff, wie ein Arm neben dem Rock: Er drückt ihn zur Mitte und trägt ihn nie auf sich
    pub outside: bool,
}
impl Cone {
    pub fn new(a: Vec3, b: Vec3, ra: f32, rb: f32) -> Self {
        Self { a, b, ra, rb, outside: false }
    }
    /// Anteil entlang der Achse, der `p` am nächsten liegt
    fn along(&self, p: Vec3) -> f32 {
        let d = self.b - self.a;
        ((p - self.a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0)
    }
    /// Abstand eines Punkts von der Haut, negativ darin
    pub fn gap(&self, p: Vec3) -> f32 {
        let t = self.along(p);
        p.distance(self.a.lerp(self.b, t)) - (self.ra + (self.rb - self.ra) * t)
    }
    /// Kürzester Weg für einen Punkt mit Abstand `thick` aus der Haut heraus, null draußen
    pub fn out_of(&self, p: Vec3, thick: f32) -> Vec3 {
        let t = self.along(p);
        let (d, r) = (p - self.a.lerp(self.b, t), self.ra + (self.rb - self.ra) * t + thick);
        let l = d.length();
        if l >= r || r <= 0.0 {
            return Vec3::ZERO;
        }
        d.normalize_or((self.b - self.a).any_orthogonal_vector().normalize_or(Vec3::Z)) * (r - l)
    }
}
/// Ein Kegel in einem Teilschritt, mit allem, was für viele Punkte gleich ist
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Part {
    pub a: Vec3A,
    /// Achse, und durch ihr Quadrat geteilt
    d: Vec3A,
    e: Vec3A,
    ra: f32,
    dr: f32,
    /// Verschiebung beider Enden seit dem letzten Teilschritt
    ma: Vec3A,
    md: Vec3A,
    outside: bool,
}
impl Part {
    /// Zwischen `x` und `y` am Anteil `to`, davor am Anteil `from`
    pub fn new(x: &Cone, y: &Cone, from: f32, to: f32, thick: f32) -> Self {
        let at = |p: Vec3, q: Vec3, k: f32| Vec3A::from(p.lerp(q, k));
        let (a, b) = (at(x.a, y.a, to), at(x.b, y.b, to));
        let (d, ma) = (b - a, a - at(x.a, y.a, from));
        let (ra, rb) = (x.ra + (y.ra - x.ra) * to + thick, x.rb + (y.rb - x.rb) * to + thick);
        let md = b - at(x.b, y.b, from) - ma;
        Self { a, d, e: d / d.length_squared().max(1e-9), ra, dr: rb - ra, ma, md, outside: y.outside }
    }
    /// Liegt `p` darin?
    pub fn reaches(&self, p: Vec3A) -> bool {
        let t = (p - self.a).dot(self.e).clamp(0.0, 1.0);
        let r = self.ra + self.dr * t;
        (p - self.a - self.d * t).length_squared() < r * r
    }
    /// Für Teile, die außen hängen: der Weg für `p` auf die Seite, auf der die Mitte `mid` des Stoffs liegt
    pub fn inward(&self, p: Vec3A, mid: Vec3A) -> Option<Vec3A> {
        let t = (p - self.a).dot(self.e).clamp(0.0, 1.0);
        let (c, r) = (self.a + self.d * t, self.ra + self.dr * t);
        let (d, to) = (p - c, mid - c);
        let to = Vec3A::new(to.x, 0.0, to.z).normalize_or_zero();
        let k = d.dot(to);
        let wide = d - to * k;
        let half = (r * r - wide.length_squared()).max(0.0).sqrt();
        (self.outside && d.length_squared() < r * r).then(|| to * (half - k))
    }
    pub fn is_outside(&self) -> bool {
        self.outside
    }
    /// Wie weit `p` in der Haut steckt, wohin es hinausgeht, und wie sich die Haut dort gerade bewegt hat
    pub fn inside(&self, p: Vec3A) -> Option<(f32, Vec3A, Vec3A)> {
        let t = (p - self.a).dot(self.e).clamp(0.0, 1.0);
        let d = p - self.a - self.d * t;
        let r = self.ra + self.dr * t;
        let l2 = d.length_squared();
        if l2 >= r * r {
            return None;
        }
        let l = l2.sqrt();
        let n = if l > 1e-5 {
            d / l
        } else {
            Vec3A::from(Vec3::from(self.d).any_orthogonal_vector().normalize_or(Vec3::Z))
        };
        Some((r - l, n, self.ma + self.md * t))
    }
}
