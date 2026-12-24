//! Die Karte der Spuren aus Sicht der CPU: wo sie liegt, und in welchen Kacheln in diesem Bild etwas zu tun ist.
use super::super::TRACKS_MARKS;
use crate::{
    Stamp, View,
    marks::{SNOWS, radius},
};
use glam::{IVec2, Vec2, Vec3};

/// Zellen je Seite, eine Zweierpotenz. Gegenstück: TRAIL_N in shaders/ground_maps.slang
pub(super) const N: i32 = 2048;
/// Zellen einer Kachel je Seite, und Kacheln der Karte
pub(super) const TILE: i32 = 32;
const TILES: i32 = N / TILE;
/// Kante der Karte in Metern
pub const SIZE: f32 = 48.0;
/// So viele Meter darf eine Spur auf einmal zuschneien. Weniger ginge in halber Genauigkeit verloren
const HEAL: f32 = 0.0005;
/// Eine Kachel, an der niemand rechnet
const REST: f32 = -1.0;

/// Was die CPU über die Karte weiß
pub struct Map {
    pub center: Vec2,
    /// Hier in der Karte liegt ihre Ecke
    pub(super) at: IVec2,
    /// So viele Zellen ist die Kamera seit dem letzten Bild gegangen, `N`: Nichts vom letzten Bild gilt noch
    pub(super) way: IVec2,
    /// Niemand hat etwas hinterlassen: Dann rechnet und liest auch niemand
    pub blank: bool,
    /// Im Bild steht noch, was nicht mehr gilt
    pub(super) stale: bool,
    /// Was in diesem Bild zu tun ist: je Kachel, wie viel zuschneit, oder [`REST`]
    todo: Vec<f32>,
    /// Kacheln mit frischen Abdrücken. Der Shader glättet sie im Bild darauf
    fresh: Vec<usize>,
    /// Abdrücke dieses Bilds. Die aus dem Gedächtnis stehen vorn und haben eine negative Dichte: Sie gelten nur, wo die
    /// Karte neu ist
    stamps: Vec<Stamp>,
    /// Welche Kachel welchen davon sieht, nach Kacheln geordnet
    seen: Vec<(u32, u32)>,
    /// Was je Zeile von Kacheln noch zuschneien muss, und welche als nächste an der Reihe ist
    debt: Vec<f32>,
    turn: usize,
}
impl Default for Map {
    fn default() -> Self {
        Self {
            center: Vec2::ZERO,
            at: IVec2::ZERO,
            way: IVec2::ZERO,
            blank: true,
            stale: true,
            todo: vec![REST; (TILES * TILES) as usize],
            fresh: vec![],
            stamps: vec![],
            seen: vec![],
            debt: vec![0.0; TILES as usize],
            turn: 0,
        }
    }
}
impl Map {
    /// Lage der Ecke für die Shader, x und y in einer Zahl
    pub fn corner(&self) -> u32 {
        (self.at.x | self.at.y << 16) as u32
    }

    /// Karte der Kamera nachführen, immer um ganze Zellen und sofort: Käme sie in großen Schritten nach, erschienen und
    /// verschwänden ferne Spuren auf einmal. Danach steht fest, wo in diesem Bild zu rechnen ist. `fresh`: alte Spuren
    /// vergessen, `passed`: so viele Sekunden seit dem letzten Bild, `off`: ausgeschaltete Ersparnisse
    pub fn follow(&mut self, v: &View, cam: Vec3, (fresh, passed): (bool, f32), off: u64) {
        let step = SIZE / N as f32;
        let want = Vec2::new(cam.x, cam.z);
        let way = ((want - self.center) / step).round();
        let anew = fresh || way.abs().max_element() >= N as f32;
        let old = (!anew).then_some(self.center);
        if anew {
            self.way = IVec2::splat(N);
            self.center = (want / step).round() * step;
            (self.blank, self.stale) = (true, true);
            self.debt.fill(0.0);
            self.fresh.clear();
        } else {
            self.center += way * step;
            self.way = way.as_ivec2();
            self.at = (self.at + self.way) & (N - 1);
        }
        self.todo.fill(REST);
        for k in std::mem::take(&mut self.fresh) {
            self.todo[k] = 0.0;
        }
        self.edges();
        self.stamp(v, old);
        let all = off & TRACKS_MARKS != 0;
        self.blank &= self.fresh.is_empty() && !all;
        if !self.blank {
            self.heal(passed * (SNOWS * v.env.snowfall + v.trail_heal), all);
        }
    }
    /// Neue Abdrücke, und die früheren am neuen Rand. `old`: Mitte der Karte im letzten Bild, `None`: Alles ist neu
    fn stamp(&mut self, v: &View, old: Option<Vec2>) {
        let area = |c: Vec2| (c - SIZE * 0.5, c + SIZE * 0.5);
        self.stamps = match &v.marks {
            Some(m) if old != Some(self.center) => m.lock().unwrap().inside(area(self.center), old.map(area)),
            _ => vec![],
        };
        self.stamps.iter_mut().for_each(|s| s.pack = -s.pack.max(1e-4));
        self.stamps.extend(&v.stamps);
        self.seen.clear();
        for (i, s) in self.stamps.iter().enumerate() {
            // Alle Zellen, die er berührt, samt seinem aufgeworfenen Rand
            let mid = ((Vec2::from(s.pos) - self.center) / SIZE + 0.5) * N as f32;
            let far = radius(s) / SIZE * N as f32;
            let (lo, hi) = ((mid - far).floor().as_ivec2(), (mid + far).ceil().as_ivec2() + 1);
            // Was von früher ist, braucht nur der Streifen, der eben erst dazukam
            let needs = |k: &usize| s.pack >= 0.0 || old.is_none() || self.todo[*k] >= 0.0;
            self.seen.extend(self.tiles(lo, hi).into_iter().filter(needs).map(|k| (k as u32, i as u32)));
        }
        self.seen.sort_unstable();
        self.seen.dedup();
        self.fresh.extend(self.seen.chunk_by(|a, b| a.0 == b.0).map(|c| c[0].0 as usize));
        for k in &self.fresh {
            self.todo[*k] = 0.0;
        }
    }
    /// Was in diesem Bild zu rechnen ist: Nummer der Kachel, wie viel zuschneit, und von wo bis wo ihre Abdrücke liegen
    pub(super) fn work(&self) -> (Vec<[u32; 4]>, Vec<Stamp>) {
        let (mut tiles, mut at) = (vec![], 0);
        for (k, heal) in self.todo.iter().enumerate().filter(|t| *t.1 >= 0.0) {
            let count = self.seen[at..].iter().take_while(|s| s.0 == k as u32).count();
            tiles.push([k as u32, heal.to_bits(), at as u32, (at + count) as u32]);
            at += count;
        }
        (tiles, self.seen.iter().map(|s| self.stamps[s.1 as usize]).collect())
    }
    /// Der Streifen, der mit der Kamera neu in die Karte kommt
    fn edges(&mut self) {
        if self.way.x >= N {
            return; // Da ist das ganze Bild leer
        }
        let end = |w: i32| if w > 0 { (N - w, N) } else { (0, -w) };
        let (x, y) = (end(self.way.x), end(self.way.y));
        let strips = [(IVec2::new(x.0, 0), IVec2::new(x.1, N)), (IVec2::new(0, y.0), IVec2::new(N, y.1))];
        for (lo, hi) in strips {
            for k in self.tiles(lo, hi) {
                self.todo[k] = 0.0;
            }
        }
    }
    /// Zuschneien: reihum so viele Zeilen von Kacheln, dass keine zu viel auf einmal nachholt. `all`: jede in jedem Bild
    fn heal(&mut self, by: f32, all: bool) {
        self.debt.iter_mut().for_each(|d| *d += by);
        let rows = if all { TILES as usize } else { ((TILES as f32 * by / HEAL).ceil() as usize).min(TILES as usize) };
        for _ in 0..rows {
            let (r, n) = (self.turn, TILES as usize);
            self.turn = (r + 1) % n;
            self.todo[r * n..(r + 1) * n].fill(std::mem::take(&mut self.debt[r]));
        }
    }
    /// Nummern der Kacheln, die diese Zellen berühren. Gezählt sind die Zellen ab der Ecke der Karte, `hi` gehört nicht
    /// dazu. Zweimal dieselbe Kachel darf vorkommen
    fn tiles(&self, lo: IVec2, hi: IVec2) -> Vec<usize> {
        let (lo, hi) = (lo.clamp(IVec2::ZERO, IVec2::splat(N)), hi.clamp(IVec2::ZERO, IVec2::splat(N)));
        if lo.x >= hi.x || lo.y >= hi.y {
            return vec![];
        }
        let (a, b) = ((lo + self.at) / TILE, (hi - 1 + self.at) / TILE);
        let place = |x: i32, y: i32| ((y % TILES) * TILES + x % TILES) as usize;
        (a.y..=b.y).flat_map(|y| (a.x..=b.x).map(move |x| place(x, y))).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::marks::Marks;
    use std::sync::{Arc, Mutex};
    const DT: f32 = 1.0 / 60.0;
    fn view(stamps: &[[f32; 2]]) -> View {
        let one = |p: &[f32; 2]| Stamp { pos: *p, dir: [0.0, 1.0], len: 0.15, width: 0.06, depth: 0.05, pack: 0.9 };
        let mut v = View { dt: DT, stamps: stamps.iter().map(one).collect(), ..Default::default() };
        v.env.snowfall = 0.0;
        v
    }
    fn busy(m: &Map) -> usize {
        m.todo.iter().filter(|h| **h >= 0.0).count()
    }
    #[test]
    fn nobody_left_a_mark() {
        let mut m = Map::default();
        m.follow(&view(&[]), Vec3::ZERO, (true, DT), 0);
        m.follow(&view(&[]), Vec3::new(3.0, 0.0, 1.0), (false, DT), 0);
        // Außerhalb der Karte zählt nicht
        m.follow(&view(&[[90.0, 0.0]]), Vec3::ZERO, (false, DT), 0);
        assert!(m.blank);
        m.follow(&view(&[]), Vec3::ZERO, (false, DT), TRACKS_MARKS);
        assert!(!m.blank);
        assert_eq!(busy(&m), (TILES * TILES) as usize);
    }
    #[test]
    fn a_step_touches_few_tiles_twice() {
        let mut m = Map::default();
        m.follow(&view(&[]), Vec3::ZERO, (true, DT), 0);
        m.follow(&view(&[[1.0, 2.0]]), Vec3::ZERO, (false, DT), 0);
        let first = m.todo.clone();
        assert!(!m.blank && (1..=9).contains(&busy(&m)));
        m.follow(&view(&[]), Vec3::ZERO, (false, DT), 0);
        assert_eq!(m.todo, first);
        m.follow(&view(&[]), Vec3::ZERO, (false, DT), 0);
        assert_eq!(busy(&m), 0);
    }
    #[test]
    fn only_the_new_edge_is_cleared() {
        let mut m = Map::default();
        m.follow(&view(&[[0.0, 0.0]]), Vec3::ZERO, (true, DT), 0);
        m.follow(&view(&[]), Vec3::ZERO, (false, DT), 0);
        let step = SIZE / N as f32;
        m.follow(&view(&[]), Vec3::new(step * 5.0, 0.0, 0.0), (false, DT), 0);
        assert_eq!((m.way, m.at), (IVec2::new(5, 0), IVec2::new(5, 0)));
        // Der Streifen liegt dort, wo vorher der gegenüberliegende Rand war
        assert_eq!(busy(&m), TILES as usize);
        assert!(m.todo[0] >= 0.0);
        m.follow(&view(&[]), Vec3::new(-step, 0.0, 0.0), (false, DT), 0);
        assert_eq!(m.at, IVec2::new(N - 1, 0));
    }
    #[test]
    fn snow_fills_every_row_in_turn() {
        let mut m = Map::default();
        let mut v = view(&[[0.0, 0.0]]);
        v.trail_heal = 0.001;
        m.follow(&v, Vec3::ZERO, (true, DT), 0);
        v.stamps.clear();
        let mut sum = vec![0.0; TILES as usize];
        for _ in 0..600 {
            m.follow(&v, Vec3::ZERO, (false, DT), 0);
            for (r, s) in sum.iter_mut().enumerate() {
                let h = m.todo[r * TILES as usize + 60];
                assert!(h <= HEAL * 1.1);
                *s += h.max(0.0);
            }
        }
        // Zehn Sekunden, höchstens eine Runde im Verzug
        assert!(sum.iter().all(|s| (0.0094..0.0102).contains(s)), "{sum:?}");
    }
    #[test]
    fn who_comes_back_finds_the_tracks() {
        let mut memory = Marks::default();
        let mut v = view(&[[0.1, 0.1], [30.0, 0.1]]);
        v.stamps.iter().for_each(|s| memory.press(*s, 0.0));
        v.marks = Some(Arc::new(Mutex::new(memory)));
        v.stamps.clear();
        let mut m = Map::default();
        m.follow(&v, Vec3::ZERO, (true, DT), 0);
        assert!(!m.blank && m.stamps.len() == 1 && m.stamps[0].pack < 0.0 && m.way == IVec2::splat(N));
        let (tiles, stamps) = m.work();
        assert_eq!(tiles.iter().map(|t| (t[3] - t[2]) as usize).sum::<usize>(), stamps.len());
        // Bei jedem Schritt nur, was am neuen Rand liegt
        m.follow(&v, Vec3::new(5.0, 0.0, 0.0), (false, DT), 0);
        assert!(m.stamps.is_empty() && m.work().1.is_empty());
        m.follow(&v, Vec3::new(8.0, 0.0, 0.0), (false, DT), 0);
        assert_eq!(m.stamps[0].pos[0], 30.0);
        assert!(!m.seen.is_empty() && m.seen.iter().all(|s| m.todo[s.0 as usize] >= 0.0));
        m.follow(&v, Vec3::new(8.0, 0.0, 0.0), (false, DT), 0);
        assert!(m.stamps.is_empty());
    }
}
