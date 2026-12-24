//! Weit weg in einer Landschaft, wo das wandernde Netz noch nicht ist: ein grober Plan aus Boden, Wasser, Straßen und
//! Brücken, und wie weit jemand auf seinem Weg nach diesem Plan ist.
use super::{
    Nav,
    roam::{GAIN, STEP},
};
use crate::scene::AgentDesc;
use glam::{Vec2, Vec3, Vec3Swizzles};
use rayon::prelude::*;
use skald_land::{Land, Line, Use, desc::SplineKind};
use skald_nav::{Far, LEAST, Spot, Stretch};

/// Kante einer Zelle in Metern, in sehr großen Ländern mehr
const CELL: f32 = 32.0;
/// Mehr Zellen je Kante gibt es nicht
const MOST: f32 = 160.0;
/// So dicht wird zwischen zwei Stellen nachgesehen
const SAMPLE: f32 = 4.0;
/// So viel mehr kostet ein Meter durch flaches Wasser, wie im Netz
const WET: f32 = 3.0;
/// So weit darf das Ziel wandern, ehe ein neuer Plan nötig ist
const DRIFT: f32 = 8.0;
/// So weit neben seinem Weg darf jemand sein, ehe er neu plant
const ASTRAY: f32 = 48.0;

/// Eine Figur, wie sie sich in diesem Land bewegt
struct Scout<'a> {
    land: &'a Land,
    wade: f32,
    /// Höhe je Meter, die sie noch hinaufkommt
    steep: f32,
}
impl Scout<'_> {
    fn soil(&self, p: Vec2) -> f32 {
        self.land.height(p, 1.0, Use::Walk)
    }
    /// Worauf man hier geht oder schwimmt, und wie tief das Wasser ist. Über einer Brücke ist es trocken
    fn top(&self, p: Vec2) -> (f32, f32) {
        let soil = self.soil(p);
        let Some(level) = self.land.water(p).filter(|w| *w > soil) else { return (soil, 0.0) };
        let deck = |l: &Line| {
            let n = l.way.within(p, l.widest * 0.5 + 0.5)?;
            l.bridges.iter().any(|b| (b[0]..=b[1]).contains(&n.s)).then(|| l.way.at(n.s).pos.y)
        };
        let deck = self.land.lines.iter().filter(|l| !l.bridges.is_empty()).find_map(deck);
        deck.map_or((level, level - soil), |y| (y, 0.0))
    }
    fn look(&self, a: Vec3, b: Vec3) -> Stretch {
        let far = a.xz().distance(b.xz());
        let n = (far / SAMPLE).ceil().max(1.0);
        let step = far / n;
        let mut out = Stretch { walk: 0.0, swim: 0.0 };
        let mut last = self.top(a.xz()).0;
        for k in 1..=n as i32 {
            let (y, depth) = self.top(a.xz().lerp(b.xz(), k as f32 / n));
            let rise = (y - last).abs() / step.max(0.1);
            last = y;
            if depth > self.wade {
                out.swim += step;
            } else if rise > self.steep {
                return Stretch::NONE;
            } else {
                out.walk += step * (1.0 + rise * 2.0) * if depth > 0.05 { WET } else { 1.0 };
            }
        }
        out
    }
}
fn scout<'a>(land: &'a Land, d: &AgentDesc) -> Scout<'a> {
    Scout { land, wade: d.wade, steep: d.slope.to_radians().tan() }
}
/// Straßen und Pfade, die man wirklich begehen kann: Sie formen den Boden und haben über Wasser Brücken
fn roads(land: &Land) -> impl Iterator<Item = &Line> {
    let kind = |l: &&Line| matches!(l.kind, SplineKind::Road | SplineKind::Path);
    land.lines.iter().filter(kind).filter(|l| l.desc.shape() > 0.0)
}
/// Alle zwei Meter eine Stelle der Straße: wie weit vom Anfang und wo
fn along(l: &Line) -> impl Iterator<Item = (f32, Vec3)> + '_ {
    let count = (l.way.length() / 2.0) as usize;
    (0..=count).map(|k| k as f32 * 2.0).map(|s| (s, l.way.at(s).pos))
}
/// Der grobe Plan eines Landes für eine Größe
pub(super) fn chart(land: &Land, d: &AgentDesc) -> Far {
    let (who, wide) = (scout(land, d), land.desc.size);
    let size = CELL.max(wide / MOST);
    let n = (wide / size).ceil().max(1.0) as usize;
    let corner = Vec2::splat(-wide * 0.5);
    let mid = |i: usize| corner + (Vec2::new((i % n) as f32, (i / n) as f32) + 0.5) * size;
    // Wo eine Straße durch eine Zelle führt, führt auch der Weg über sie
    let cells = Far::new(corner, size, n, vec![Vec3::ZERO; n * n]);
    let mut paved: Vec<Option<(f32, Vec3)>> = vec![None; n * n];
    for (_, p) in roads(land).flat_map(along) {
        let Some(i) = cells.cell(p.xz()) else { continue };
        let away = p.xz().distance_squared(mid(i));
        if paved[i].is_none_or(|b| away < b.0) {
            paved[i] = Some((away, p));
        }
    }
    let wild = |i: usize| {
        let r = size * 0.25;
        let near = [Vec2::ZERO, Vec2::new(r, 0.0), Vec2::new(-r, 0.0), Vec2::new(0.0, r), Vec2::new(0.0, -r)];
        let all = near.map(|d| mid(i) + d);
        let dry = all.into_iter().find(|p| who.top(*p).1 <= who.wade);
        let p = dry.unwrap_or(all[0]);
        Vec3::new(p.x, who.top(p).0, p.y)
    };
    let spots = (0..n * n).into_par_iter().map(|i| paved[i].map_or_else(|| wild(i), |b| b.1)).collect();
    let mut far = Far::new(corner, size, n, spots);
    let link = |i: usize| far.ends(i).map(|e| e.map_or(Stretch::NONE, |(a, b)| who.look(a, b)));
    let links = (0..n * n).into_par_iter().map(link).collect();
    far.lay(links);
    roads(land).for_each(|l| pave(&mut far, &who, l));
    far
}
/// Eine Straße verbindet die Zellen, durch die sie führt, egal wie sie sich dazwischen windet
fn pave(far: &mut Far, who: &Scout, l: &Line) {
    // Von der Stelle einer Zelle auf die Straße: Meter vom Anfang und was es bis dorthin kostet
    let enter = |far: &Far, i: usize| {
        let spot = far.spots()[i];
        let n = l.way.within(spot.xz(), far.size() * 1.5)?;
        if n.away < 0.5 {
            return Some((n.s, 0.0));
        }
        let s = who.look(spot, l.way.at(n.s).pos);
        (s.walk.is_finite() && s.swim <= 0.0).then_some((n.s, s.walk))
    };
    let mut last: Option<(usize, Option<(f32, f32)>)> = None;
    for (_, p) in along(l) {
        let Some(i) = far.cell(p.xz()) else {
            last = None;
            continue;
        };
        if last.is_some_and(|b| b.0 == i) {
            continue;
        }
        let own = enter(far, i);
        if let (Some((j, Some(a))), Some(b)) = (last, own) {
            far.join(j, i, l.way.ahead(a.0, b.0).abs() * LEAST + a.1 + b.1);
        }
        last = Some((i, own));
    }
}

/// Ein Weg nach dem groben Plan und wie weit jemand auf ihm ist
#[derive(Clone)]
pub(super) struct Trek {
    goal: Vec3,
    points: Vec<Vec3>,
    /// Meter entlang der Punkte: so weit ist er sicher schon, und dorthin geht er gerade
    done: f32,
    next: f32,
    /// So viele Zellen brauchte die Suche
    pub cost: usize,
}
impl Trek {
    /// `deep`: Kosten je Meter im tiefen Wasser, 0 = schwimmt nicht
    pub fn new(far: &Far, land: &Land, d: &AgentDesc, (from, goal): (Vec3, Vec3), deep: f32) -> Self {
        let who = scout(land, d);
        // Auch dass keiner hinführt, bleibt gemerkt, sonst fragte er in jedem Bild
        let found = far.find(from, goal, deep, &|a, b| who.look(a, b));
        let (way, cost) = found.unwrap_or_else(|| (vec![], far.spots().len()));
        let points = std::iter::once(from).chain(way).collect();
        Self { goal, points, done: 0.0, next: 0.0, cost }
    }
    /// Führt überhaupt ein Weg hin?
    pub fn leads(&self) -> bool {
        self.points.len() > 1
    }
    /// Gilt er noch für jemanden, der hier steht und dorthin will?
    pub fn fits(&self, p: Vec3, goal: Vec3) -> bool {
        let astray = self.at(self.done).xz().distance(p.xz()) - (self.next - self.done);
        goal.distance(self.goal) < DRIFT && astray < ASTRAY
    }
    /// Jeder Abschnitt: sein Anfang in Metern, beide Enden
    fn parts(&self) -> impl Iterator<Item = (f32, Vec3, Vec3)> + '_ {
        self.points.windows(2).scan(0.0, |s, w| {
            let from = *s;
            *s += w[0].xz().distance(w[1].xz());
            Some((from, w[0], w[1]))
        })
    }
    fn at(&self, s: f32) -> Vec3 {
        let Some((from, a, b)) = self.parts().take_while(|p| p.0 <= s).last() else { return self.points[0] };
        a.lerp(b, ((s - from) / a.xz().distance(b.xz()).max(0.01)).clamp(0.0, 1.0))
    }
    /// Die fernste Stelle auf dem Weg, für die `good` eine auf dem Netz weiß. Zurück geht es nie: So kommt jeder an
    /// oder bleibt stehen, aber niemand läuft hin und her
    pub fn next(&mut self, p: Vec3, reach: f32, good: impl Fn(Vec3) -> Option<Spot>) -> Option<Spot> {
        if self.at(self.next).xz().distance(p.xz()) < GAIN {
            self.done = self.next;
        }
        let (lo, hi) = (self.done + GAIN, self.done + reach);
        let end = self.parts().last().map_or(0.0, |(s, a, b)| s + a.xz().distance(b.xz()));
        // Die Stellen des Plans selbst zählen auch: Auf einer Brücke weiß nur er, wie hoch es ist
        let mut all: Vec<f32> = self.parts().map(|p| p.0).chain([end]).filter(|s| (lo..=hi).contains(s)).collect();
        let steps = ((hi.min(end) - lo) / STEP).max(-1.0) as i32;
        all.extend((0..=steps).map(|k| lo + k as f32 * STEP).filter(|s| *s <= end));
        all.sort_by(|a, b| b.total_cmp(a));
        let (s, spot) = all.into_iter().find_map(|s| Some((s, good(self.at(s))?)))?;
        self.next = s;
        Some(spot)
    }
}

impl Nav {
    /// Die Stellen eines weiten Wegs nach dem groben Plan, auch dort, wo gerade kein Netz ist. Für den, der nicht
    /// wirklich geht. `None`: Es gibt keinen Plan, oder es führt kein Weg hin
    pub fn outline(&self, net: usize, from: Vec3, goal: Vec3) -> Option<Vec<Vec3>> {
        let (n, g) = (&self.nets[net], self.grove.as_ref()?);
        let t = Trek::new(n.far.as_ref()?, &g.country.land, &n.desc, (from, goal), 0.0);
        t.leads().then_some(t.points)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_land::{LandDesc, Sources};

    /// Ein tiefer Fluss von Nord nach Süd und weit unten eine Straße mit ihrer Brücke
    const LAND: &str = r#"
size = 512
base = 40
[[layer]]
kind = "tilt"
height = 6
angle = 180
[[layer]]
kind = "river"
name = "stream"
from = [0, -250]
to = [0, 250]
width = [14, 14]
depth = 3.5
wind = 0
[[spline]]
name = "road"
kind = "road"
rows = """
-230 190
 230 190
"""
"#;
    fn land() -> Land {
        let d = LandDesc::parse(&[("bridge.toml".into(), LAND.into())]).unwrap();
        Land::new(d, &Sources { read: &|n| anyhow::bail!("no file {n}"), keep: None }).unwrap()
    }
    #[test]
    fn a_plan_leads_over_the_bridge() {
        let (l, d) = (land(), AgentDesc::default());
        let far = chart(&l, &d);
        let who = scout(&l, &d);
        let ends = (Vec3::new(-150.0, 40.0, -150.0), Vec3::new(150.0, 40.0, -150.0));
        let t = Trek::new(&far, &l, &d, ends, 0.0);
        assert!(t.points.iter().any(|p| p.z > 160.0), "{:?}", t.points);
        let swims: f32 = t.points.windows(2).map(|w| who.look(w[0], w[1]).swim).sum();
        assert!(swims <= 0.0, "it swims {swims} m: {:?}", t.points);
        // Wer schwimmt, geht geradeaus
        let t = Trek::new(&far, &l, &d, ends, 2.0);
        assert!(t.points.iter().all(|p| p.z < 0.0), "{:?}", t.points);
    }
    #[test]
    fn a_trek_never_goes_back() {
        let points = vec![Vec3::ZERO, Vec3::new(0.0, 0.0, -100.0), Vec3::new(10.0, 0.0, -100.0), Vec3::X * 10.0];
        let mut t = Trek { goal: Vec3::X * 10.0, points, done: 0.0, next: 0.0, cost: 0 };
        // Das Netz reicht 60 m weit. Das Ziel liegt gleich nebenan, aber dorthin führt nur der lange Weg
        let far = |from: Vec3| move |p: Vec3| (p.distance(from) < 60.0 && p.x < 5.0 || p.z < -60.0).then_some(p);
        let spot = |p: Option<Vec3>| p.map(|at| Spot { at, poly: 0 });
        let mut at = Vec3::ZERO;
        let mut seen = vec![];
        for _ in 0..12 {
            let good = far(at);
            let Some(s) = t.next(at, 80.0, |p| spot(good(p))) else { break };
            seen.push(t.next);
            at = s.at;
        }
        assert!(seen.len() > 1 && seen.is_sorted_by(|a, b| a < b), "{seen:?}");
        assert!(t.fits(at, Vec3::X * 10.0) && !t.fits(at, Vec3::X * 30.0) && !t.fits(at + Vec3::X * 90.0, t.goal));
    }
}
