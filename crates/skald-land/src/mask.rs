//! `where` ausgerechnet: wie sehr etwas an einer Stelle gilt, 0 bis 1.
use crate::{
    desc::Where,
    field::Field,
    line::Line,
    noise::{fbm, smooth},
};
use anyhow::{Result, bail};
use glam::Vec2;

/// Was man über eine Stelle weiß
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Facts {
    pub height: f32,
    /// Grad
    pub slope: f32,
    /// Richtung bergab in der Ebene
    pub down: Vec2,
    pub moist: f32,
    pub light: f32,
    pub curve: f32,
    pub cover: f32,
}
/// Karten des ganzen Landes, aus denen die Facts kommen
#[derive(Clone, Debug)]
pub struct Maps {
    pub moist: Field,
    pub light: Field,
    pub curve: Field,
    /// Anteil des Bodens unter hohen Pflanzen. Null, bis der Wald steht
    pub cover: Field,
    /// Wald außerhalb des Landes, grob
    pub beyond: Option<Field>,
}
/// Alles, worauf sich eine Bedingung beziehen kann, so weit es schon da ist
#[derive(Clone, Copy)]
pub struct Setting<'a> {
    pub lines: &'a [Line],
    /// Abstand zum nächsten See
    pub lakes: Option<&'a Field>,
    pub sea: Option<f32>,
    pub field: Option<&'a Field>,
    /// Was außerhalb davon gilt
    pub far: Option<&'a Field>,
    pub maps: Option<&'a Maps>,
}
impl Maps {
    /// Wie dicht hohe Pflanzen stehen
    pub fn wood(&self, p: Vec2) -> f32 {
        if self.cover.covers(p) {
            return self.cover.linear(p);
        }
        self.beyond.as_ref().filter(|f| f.covers(p)).map_or(0.0, |f| f.linear(p))
    }
}
impl Setting<'_> {
    pub fn facts(&self, p: Vec2, height: f32) -> Facts {
        let g = self.slope(p);
        self.facts_on(p, height, g)
    }
    /// Gefälle des Rasters, draußen das des groben
    pub fn slope(&self, p: Vec2) -> Vec2 {
        self.fall(p, 0.0)
    }
    /// Dasselbe, mindestens über so viele Meter nach jeder Seite
    pub fn fall(&self, p: Vec2, e: f32) -> Vec2 {
        let far = self.far.filter(|f| f.covers(p) && self.field.is_none_or(|f| !f.covers(p)));
        far.or(self.field).map_or(Vec2::ZERO, |f| f.fall(p, e.max(f.step)))
    }
    /// Mit bekanntem Gefälle
    pub fn facts_on(&self, p: Vec2, height: f32, g: Vec2) -> Facts {
        let mut f = Facts { height, moist: 0.4, light: 1.0, down: -g.normalize_or_zero(), ..Default::default() };
        f.slope = g.length().atan().to_degrees();
        if let Some(m) = self.maps {
            (f.moist, f.light) = (m.moist.linear(p), m.light.linear(p));
            f.curve = m.curve.linear(p);
            f.cover = m.wood(p);
            if !m.moist.covers(p) {
                // Weiter draußen weiß niemand etwas: Was am Rand gilt, klingt aus
                let edge = Vec2::new(m.moist.lo, m.moist.hi());
                let k = smooth(0.0, 260.0, p.distance(p.clamp(Vec2::splat(edge.x), Vec2::splat(edge.y))));
                f.moist += (0.4 - f.moist) * k;
                f.light += (1.0 - f.light) * k;
                f.curve *= 1.0 - k;
            }
        }
        f
    }
}

#[derive(Clone, Debug)]
struct Rule {
    lines: Vec<usize>,
    lakes: bool,
    sea: bool,
    far: f32,
    away: bool,
}
impl Rule {
    /// 1 = nah, 0 = fern
    fn close(&self, p: Vec2, height: f32, s: &Setting) -> f32 {
        let (a, b) = (self.far * 0.75, self.far * 1.25 + 0.01);
        let mut d = b;
        for i in &self.lines {
            let l = &s.lines[*i];
            if let Some(n) = l.way.within(p, d + l.widest * 0.5) {
                d = d.min((n.away - l.way.at(n.s).width * 0.5).max(0.0));
            }
        }
        if self.lakes {
            d = s.lakes.map_or(d, |f| d.min(f.linear(p)));
        }
        if self.sea
            && let Some(sea) = s.sea
        {
            // Wie weit das Meer ist, sagt die Höhe darüber gut genug
            d = d.min((height - sea).max(0.0) * 6.0);
        }
        1.0 - smooth(a, b, d)
    }
}
#[derive(Clone, Debug)]
pub struct Mask {
    w: Where,
    rules: Vec<Rule>,
    seed: u32,
    all: bool,
}
/// Spanne mit weichem Rand. An den Grenzen, die der Wert ohnehin nicht überschreitet, blendet nichts aus
fn span(r: Option<[f32; 2]>, x: f32, fade: f32, least: f32, most: f32) -> f32 {
    let Some([a, b]) = r else { return 1.0 };
    let f = ((b - a).abs() * fade).max(1e-4) * 0.5;
    let up = if a <= least { 1.0 } else { smooth(a - f, a + f, x) };
    let down = if b >= most { 1.0 } else { 1.0 - smooth(b - f, b + f, x) };
    up * down
}
impl Mask {
    pub fn new(w: &Where, lines: &[Line], lakes: &[String], seed: u32) -> Result<Self> {
        let mut rules = vec![];
        for (away, map) in [(false, &w.near), (true, &w.away)] {
            for (name, far) in map {
                let mut r = Rule { lines: vec![], lakes: false, sea: false, far: far.max(0.0), away };
                r.lines = (0..lines.len()).filter(|i| lines[*i].is(name)).collect();
                match name.as_str() {
                    "water" => {
                        r.lines = (0..lines.len()).filter(|i| lines[*i].is("river")).collect();
                        (r.lakes, r.sea) = (true, true);
                    }
                    "lake" => r.lakes = true,
                    "sea" => r.sea = true,
                    "river" | "road" | "path" | "fence" | "wall" | "cable" | "line" => {}
                    _ if lakes.contains(name) => r.lakes = true,
                    _ if r.lines.is_empty() => {
                        let all: Vec<&str> = lines.iter().map(|l| l.name.as_str()).collect();
                        bail!(
                            "near/away: '{name}' is no spline or river. Kinds: road, path, river, lake, sea, water, fence, \
                             wall, cable, line. Names: {}",
                            all.join(", ")
                        );
                    }
                    _ => {}
                }
                rules.push(r);
            }
        }
        Ok(Self { w: w.clone(), rules, seed, all: w.everywhere() })
    }
    pub fn everywhere(&self) -> bool {
        self.all
    }
    /// Kreis und Vieleck allein. Schließt schnell aus, was sicher nicht dazugehört
    pub fn place(&self, p: Vec2) -> f32 {
        let w = &self.w;
        let mut k = 1.0;
        let soft = w.soft.max(0.01);
        if let Some(at) = w.at {
            k *= 1.0 - smooth(w.radius - soft * 0.5, w.radius + soft * 0.5, p.distance(at.into()));
        }
        if k > 0.0 && w.area.len() > 2 {
            k *= smooth(-soft * 0.5, soft * 0.5, inside(&w.area, p));
        }
        k
    }
    pub fn weight(&self, p: Vec2, f: &Facts, s: &Setting) -> f32 {
        if self.all {
            return 1.0;
        }
        let w = &self.w;
        let mut k = self.place(p);
        if k <= 0.0 {
            return 0.0;
        }
        k *= span(w.height, f.height, w.fade, f32::MIN, f32::MAX);
        k *= span(w.slope, f.slope, w.fade, 0.0, 90.0);
        k *= span(w.moist, f.moist, w.fade, 0.0, 1.0);
        k *= span(w.light, f.light, w.fade, 0.0, 1.0);
        k *= span(w.curve, f.curve, w.fade, -1.0, 1.0);
        k *= span(w.cover, f.cover, w.fade, 0.0, 1.0);
        if let Some([dir, wide]) = w.faces {
            let d = Vec2::new(dir.to_radians().sin(), -dir.to_radians().cos());
            let off = f.down.dot(d).clamp(-1.0, 1.0).acos().to_degrees();
            let half = wide * 0.5;
            k *= (1.0 - smooth(half * 0.8, half * 1.2 + 1.0, off)) * smooth(0.5, 4.0, f.slope);
        }
        if k > 0.0
            && let Some([size, share]) = w.noise
        {
            k *= patch(p, size, share, self.seed);
        }
        // Nah heißt: an irgendeinem davon. Fern heißt: von allen
        let mut close: Option<f32> = None;
        for r in &self.rules {
            if k <= 0.0 {
                return 0.0;
            }
            let c = r.close(p, f.height, s);
            if r.away {
                k *= 1.0 - c;
            } else {
                close = Some(close.unwrap_or(0.0).max(c));
            }
        }
        k * close.unwrap_or(1.0)
    }
}
/// Flecken dieser Größe, die diesen Anteil der Fläche bedecken
pub fn patch(p: Vec2, size: f32, share: f32, seed: u32) -> f32 {
    let v = fbm(p / size.max(0.1), seed ^ 0x51AB, 3, 0.5, 0.0);
    // Das Rauschen ist fast normalverteilt mit dieser Breite: hier gleichmäßig zwischen 0 und 1
    let u = 1.0 / (1.0 + (-v / 0.27 * 1.702).exp());
    smooth(1.0 - share - 0.06, 1.0 - share + 0.06, u)
}
/// Abstand zum Rand eines Vielecks, innen positiv
pub fn inside(area: &[[f32; 2]], p: Vec2) -> f32 {
    let (mut d, mut odd) = (f32::MAX, false);
    let mut a = Vec2::from(area[area.len() - 1]);
    for b in area {
        let b = Vec2::from(*b);
        let (e, w) = (b - a, p - a);
        d = d.min((w - e * (w.dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0)).length_squared());
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            odd = !odd;
        }
        a = b;
    }
    if odd { d.sqrt() } else { -d.sqrt() }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NONE: Setting = Setting { lines: &[], lakes: None, sea: None, field: None, far: None, maps: None };
    fn mask(t: &str) -> Mask {
        Mask::new(&toml::from_str(t).unwrap(), &[], &[], 5).unwrap()
    }
    #[test]
    fn patches_cover_their_share() {
        for share in [0.15, 0.5, 0.8] {
            let n = 200;
            let sum: f32 =
                (0..n * n).map(|k| patch(Vec2::new((k % n) as f32, (k / n) as f32) * 7.0, 30.0, share, 3)).sum();
            assert!((sum / (n * n) as f32 - share).abs() < 0.06, "{share} {}", sum / (n * n) as f32);
        }
    }
    #[test]
    fn conditions_multiply_and_keep_natural_limits() {
        let m = mask("slope = [30, 90]\nmoist = [0.2, 1]");
        let f = |slope, moist| Facts { slope, moist, ..Default::default() };
        assert_eq!(m.weight(Vec2::ZERO, &f(60.0, 1.0), &NONE), 1.0);
        assert_eq!(m.weight(Vec2::ZERO, &f(10.0, 1.0), &NONE), 0.0);
        assert!((m.weight(Vec2::ZERO, &f(30.0, 1.0), &NONE) - 0.5).abs() < 1e-3);
        let m = mask("faces = [180, 90]");
        let south = Facts { slope: 20.0, down: Vec2::Y, ..Default::default() };
        assert_eq!(m.weight(Vec2::ZERO, &south, &NONE), 1.0);
        assert_eq!(m.weight(Vec2::ZERO, &Facts { down: Vec2::X, ..south }, &NONE), 0.0);
    }
    #[test]
    fn polygons_and_circles() {
        let m = mask("area = [[0, 0], [100, 0], [100, 100], [0, 100]]\nsoft = 10");
        let at = |x, y| m.weight(Vec2::new(x, y), &Facts::default(), &NONE);
        assert_eq!((at(50.0, 50.0), at(-20.0, 50.0)), (1.0, 0.0));
        assert!((at(0.0, 50.0) - 0.5).abs() < 1e-3);
        assert!(Mask::new(&toml::from_str("near = { nothing = 3 }").unwrap(), &[], &[], 1).is_err());
    }
}
