//! Weite Wege grob im Voraus: alle paar Dutzend Meter eine Stelle, dazu was es kostet, von ihr zu ihren Nachbarn zu
//! gehen. Ein Netz, das mitwandert, reicht nur um die herum, die gerade da sind. Hier steht, ob es dahinter links um den
//! See geht oder rechts über die Brücke.
use glam::{Vec2, Vec3, Vec3Swizzles};
use std::{cmp::Reverse, collections::BinaryHeap};

/// Was zwischen zwei Stellen liegt
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    /// Meter zu Fuß, mühsame zählen mehr. Unendlich: kein Durchgang
    pub walk: f32,
    /// Meter durch tiefes Wasser
    pub swim: f32,
}
impl Stretch {
    pub const NONE: Self = Self { walk: f32::INFINITY, swim: 0.0 };
    /// `deep`: Kosten je Meter im tiefen Wasser, 0 = schwimmt nicht
    fn cost(self, deep: f32) -> f32 {
        if self.swim <= 0.0 {
            self.walk
        } else if deep > 0.0 {
            self.walk + self.swim * deep
        } else {
            f32::INFINITY
        }
    }
}
/// So viel kostet ein Meter mindestens: Auf einer Straße geht es sich leichter
pub const LEAST: f32 = 0.8;
/// Die Hälfte der acht Nachbarn, die übrigen kennen einen selbst
const SIDES: [(i32, i32); 4] = [(1, 0), (1, 1), (0, 1), (-1, 1)];

#[derive(Clone, Debug)]
pub struct Far {
    corner: Vec2,
    /// Kante einer Zelle in Metern
    size: f32,
    n: i32,
    /// In jeder Zelle die Stelle, über die ein Weg durch sie führt
    spots: Vec<Vec3>,
    links: Vec<[Stretch; 4]>,
}
impl Far {
    /// `n` × `n` Zellen ab der Ecke, zeilenweise entlang x. Noch führt kein Weg von einer zur anderen
    pub fn new(corner: Vec2, size: f32, n: usize, spots: Vec<Vec3>) -> Self {
        assert_eq!(spots.len(), n * n);
        let links = vec![[Stretch::NONE; 4]; spots.len()];
        Self { corner, size, n: n as i32, spots, links }
    }
    pub fn size(&self) -> f32 {
        self.size
    }
    pub fn spots(&self) -> &[Vec3] {
        &self.spots
    }
    fn number(&self, c: (i32, i32)) -> Option<usize> {
        let own = 0..self.n;
        (own.contains(&c.0) && own.contains(&c.1)).then_some((c.1 * self.n + c.0) as usize)
    }
    fn place(&self, i: usize) -> (i32, i32) {
        (i as i32 % self.n, i as i32 / self.n)
    }
    /// Nummer der Zelle, in der `p` liegt
    pub fn cell(&self, p: Vec2) -> Option<usize> {
        let c = ((p - self.corner) / self.size).floor();
        self.number((c.x as i32, c.y as i32))
    }
    /// Anfang und Ende der vier Strecken, die zu einer Zelle gehören
    pub fn ends(&self, i: usize) -> [Option<(Vec3, Vec3)>; 4] {
        let at = self.place(i);
        SIDES.map(|(x, z)| Some((self.spots[i], self.spots[self.number((at.0 + x, at.1 + z))?])))
    }
    /// Alle Strecken auf einmal, in derselben Ordnung
    pub fn lay(&mut self, links: Vec<[Stretch; 4]>) {
        assert_eq!(links.len(), self.spots.len());
        self.links = links;
    }
    /// Ein Weg zwischen zwei Nachbarn, von dem die Strecke in der Luftlinie nichts weiß. Der günstigere gilt
    pub fn join(&mut self, a: usize, b: usize, walk: f32) {
        let (p, q) = (self.place(a), self.place(b));
        let step = (q.0 - p.0, q.1 - p.1);
        let slot = |s: (i32, i32)| SIDES.iter().position(|k| *k == s);
        let own = slot(step).map(|k| (a, k)).or_else(|| slot((-step.0, -step.1)).map(|k| (b, k)));
        let Some((i, k)) = own else { return };
        let had = self.links[i][k];
        if had.swim > 0.0 || had.walk > walk {
            self.links[i][k] = Stretch { walk, swim: 0.0 };
        }
    }
    /// Die Zellen um diese herum und was bis dorthin liegt
    fn around(&self, i: usize) -> impl Iterator<Item = (usize, Stretch)> + '_ {
        let at = self.place(i);
        (0..8).filter_map(move |k: usize| {
            let (x, z) = SIDES[k % 4];
            let sign = if k < 4 { 1 } else { -1 };
            let to = self.number((at.0 + x * sign, at.1 + z * sign))?;
            Some((to, self.links[if k < 4 { i } else { to }][k % 4]))
        })
    }
    /// Stellen auf dem günstigsten Weg, zuletzt das Ziel, und wie viele Zellen dafür nötig waren. `look`: was zwischen
    /// zwei beliebigen nahen Orten liegt. `None`: Es führt keiner hin, oder die beiden liegen draußen
    pub fn find(
        &self,
        from: Vec3,
        to: Vec3,
        deep: f32,
        look: &dyn Fn(Vec3, Vec3) -> Stretch,
    ) -> Option<(Vec<Vec3>, usize)> {
        let (first, last) = (self.cell(from.xz())?, self.cell(to.xz())?);
        if from.xz().distance(to.xz()) < self.size * 2.0 && look(from, to).cost(deep).is_finite() {
            return Some((vec![to], 1));
        }
        let near = |i: usize| std::iter::once(i).chain(self.around(i).map(|a| a.0));
        // So viel fehlt von dort noch bis ans Ziel
        let tail: Vec<(usize, f32)> = near(last).map(|i| (i, look(self.spots[i], to).cost(deep))).collect();
        let rest = |i: usize| self.spots[i].xz().distance(to.xz()) * LEAST;
        let mut cost = vec![f32::INFINITY; self.spots.len()];
        let mut back = vec![u32::MAX; self.spots.len()];
        let mut done = vec![false; self.spots.len()];
        let mut open = BinaryHeap::new();
        // Zahlen ab 0 stehen als Bits in derselben Reihenfolge
        let key = |c: f32, i: usize| Reverse(((c + rest(i)).to_bits(), i as u32));
        for i in near(first) {
            let c = look(from, self.spots[i]).cost(deep);
            if c.is_finite() {
                cost[i] = c;
                open.push(key(c, i));
            }
        }
        let mut best = (f32::INFINITY, u32::MAX);
        let mut seen = 0;
        while let Some(Reverse((total, i))) = open.pop() {
            let at = i as usize;
            if f32::from_bits(total) >= best.0 {
                break;
            }
            if std::mem::replace(&mut done[at], true) {
                continue;
            }
            seen += 1;
            if let Some((_, t)) = tail.iter().find(|t| t.0 == at)
                && cost[at] + t < best.0
            {
                best = (cost[at] + t, i);
            }
            for (n, l) in self.around(at) {
                let c = cost[at] + l.cost(deep);
                if c < cost[n] && !done[n] {
                    (cost[n], back[n]) = (c, i);
                    open.push(key(c, n));
                }
            }
        }
        if best.1 == u32::MAX {
            return None;
        }
        let mut out = vec![to];
        let mut i = best.1;
        while i != u32::MAX {
            out.push(self.spots[i as usize]);
            i = back[i as usize];
        }
        out.reverse();
        Some((out, seen))
    }
    pub fn bytes(&self) -> usize {
        self.spots.len() * (size_of::<Vec3>() + size_of::<[Stretch; 4]>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 20 × 20 Zellen von 32 m
    const N: usize = 20;
    const SIZE: f32 = 32.0;

    /// Ein Fluss auf der Linie x = 0, zwischen z = 200 und z = 220 führt etwas hinüber
    fn look(a: Vec3, b: Vec3) -> Stretch {
        let far = a.xz().distance(b.xz());
        let wet = a.x * b.x < 0.0 && {
            let z = a.z + (b.z - a.z) * a.x / (a.x - b.x);
            !(200.0..220.0).contains(&z)
        };
        if wet { Stretch { walk: far - 8.0, swim: 8.0 } } else { Stretch { walk: far, swim: 0.0 } }
    }
    fn far(look: &dyn Fn(Vec3, Vec3) -> Stretch) -> Far {
        let corner = Vec2::splat(N as f32 * SIZE * -0.5);
        let spot = |i: usize| (corner + (Vec2::new((i % N) as f32, (i / N) as f32) + 0.5) * SIZE).extend(0.0).xzy();
        let mut f = Far::new(corner, SIZE, N, (0..N * N).map(spot).collect());
        let links = (0..N * N).map(|i| f.ends(i).map(|e| e.map_or(Stretch::NONE, |(a, b)| look(a, b)))).collect();
        f.lay(links);
        f
    }
    fn length(from: Vec3, way: &[Vec3]) -> f32 {
        let mut last = from;
        way.iter().map(|p| std::mem::replace(&mut last, *p).distance(*p)).sum()
    }
    #[test]
    fn it_goes_round_by_the_bridge_or_swims() {
        let f = far(&look);
        let (a, b) = (Vec3::new(-150.0, 0.0, -100.0), Vec3::new(150.0, 0.0, -90.0));
        let (way, seen) = f.find(a, b, 0.0, &look).unwrap();
        assert_eq!(way.last(), Some(&b));
        let over = way.windows(2).filter(|w| w[0].x * w[1].x < 0.0).collect::<Vec<_>>();
        assert!(over.len() == 1 && (190.0..230.0).contains(&over[0][0].z), "{way:?}");
        assert!((600.0..900.0).contains(&length(a, &way)), "{}", length(a, &way));
        assert!(seen <= N * N);
        // Wer schwimmt, spart sich den Umweg
        let (swim, _) = f.find(a, b, 3.0, &look).unwrap();
        assert!(length(a, &swim) < 360.0, "{swim:?}");
        // Und zweimal dasselbe
        assert_eq!(f.find(a, b, 0.0, &look).unwrap().0, way);
    }
    #[test]
    fn no_way_is_no_answer() {
        let shut = |a: Vec3, b: Vec3| if a.x * b.x < 0.0 { Stretch::NONE } else { look(a, b) };
        let mut f = far(&shut);
        let (a, b) = (Vec3::new(-150.0, 0.0, -100.0), Vec3::new(150.0, 0.0, -90.0));
        assert!(f.find(a, b, 0.0, &shut).is_none());
        assert!(f.find(a, Vec3::new(9000.0, 0.0, 0.0), 0.0, &shut).is_none(), "outside");
        // Eine Straße führt doch hinüber, weit oben
        let at = |x: f32| f.cell(Vec2::new(x, -300.0)).unwrap();
        let (l, r) = (at(-10.0), at(10.0));
        f.join(r, l, 30.0);
        let (way, _) = f.find(a, b, 0.0, &shut).unwrap();
        assert!(way.contains(&f.spots()[l]) && way.contains(&f.spots()[r]), "{way:?}");
    }
    #[test]
    fn who_is_close_goes_straight() {
        let f = far(&look);
        let (a, b) = (Vec3::new(-50.0, 0.0, 0.0), Vec3::new(-50.0, 0.0, 40.0));
        assert_eq!(f.find(a, b, 0.0, &look).unwrap().0, [b]);
    }
}
