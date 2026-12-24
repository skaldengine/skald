//! Spuren im Schnee: eine Karte um die Kamera, in die Füße und Körper drücken und die langsam zuschneit.
//!
//! Die Karte liegt wie eine endlose Kachel in der Welt: Geht die Kamera weiter, bleibt stehen, was schon da ist, nur am
//! Rand kommt Neues dazu. Gerechnet wird je Bild in den wenigen Kacheln, in denen sich etwas ändert.
use super::{Ctx, TRACKS_MARKS};
use crate::{Stamp, View};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::{IVec2, Vec2, Vec3};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

/// Zellen je Seite, eine Zweierpotenz. Gegenstück: TRAIL_N in shaders/ground_maps.slang
const N: i32 = 2048;
/// Zellen einer Kachel je Seite, und Kacheln der Karte
const TILE: i32 = 32;
const TILES: i32 = N / TILE;
/// Kante der Karte in Metern
pub const SIZE: f32 = 48.0;
/// So viele Meter darf eine Spur auf einmal zuschneien. Weniger ginge in halber Genauigkeit verloren
const HEAL: f32 = 0.0005;
/// Eine Kachel, an der niemand rechnet
const REST: f32 = -1.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TrailPush {
    s: u64,
    tiles: u64,
    count: u32,
    img: u32,
    at: [i32; 2],
    way: [i32; 2],
    center: [f32; 2],
    size: f32,
    pad: u32,
}

pub struct Tracks {
    pipe: Pipe,
    pub img: Image,
    pub map: Map,
}
/// Was die CPU über die Karte weiß
pub struct Map {
    pub center: Vec2,
    /// Hier in der Karte liegt ihre Ecke
    at: IVec2,
    /// So viele Zellen ist die Kamera seit dem letzten Bild gegangen
    way: IVec2,
    /// Niemand hat etwas hinterlassen: Dann rechnet und liest auch niemand
    pub blank: bool,
    /// Im Bild steht noch, was nicht mehr gilt
    stale: bool,
    /// Was in diesem Bild zu tun ist: je Kachel, wie viel zuschneit, oder [`REST`]
    todo: Vec<f32>,
    /// Kacheln mit frischen Abdrücken. Der Shader glättet sie im Bild darauf
    fresh: Vec<usize>,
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
    /// vergessen, `off`: ausgeschaltete Ersparnisse
    pub fn follow(&mut self, v: &View, cam: Vec3, fresh: bool, off: u64) {
        let step = SIZE / N as f32;
        let want = Vec2::new(cam.x, cam.z);
        let way = ((want - self.center) / step).round();
        self.way = IVec2::ZERO;
        if fresh || way.abs().max_element() >= N as f32 {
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
        for s in &v.stamps {
            self.stamp(s);
        }
        let all = off & TRACKS_MARKS != 0;
        self.blank &= self.fresh.is_empty() && !all;
        if self.blank {
            return;
        }
        self.edges();
        self.heal(v.dt * (0.0006 * v.env.snowfall + v.trail_heal), all);
    }
    /// Kacheln, die ein Abdruck berührt, samt seinem aufgeworfenen Rand
    fn stamp(&mut self, s: &Stamp) {
        let mid = ((Vec2::from(s.pos) - self.center) / SIZE + 0.5) * N as f32;
        let far = 2.4 * s.len.max(s.width) / SIZE * N as f32;
        let (lo, hi) = ((mid - far).floor().as_ivec2(), (mid + far).ceil().as_ivec2() + 1);
        for k in self.tiles(lo, hi) {
            if !self.fresh.contains(&k) {
                self.fresh.push(k);
            }
            self.todo[k] = 0.0;
        }
    }
    /// Der Streifen, der mit der Kamera neu in die Karte kommt
    fn edges(&mut self) {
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
impl Tracks {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines) -> Result<Self> {
        let desc = ImageDesc::d2("tracks", vk::Format::R16G16_SFLOAT, N as u32, N as u32).storage();
        Ok(Self { pipe: pl.compute("trail.slang", "trails"), img: gpu.image(&desc)?, map: Map::default() })
    }
    pub fn record(&mut self, cmd: &Cmd, x: &Ctx) {
        let m = &mut self.map;
        if m.blank {
            return;
        }
        if std::mem::take(&mut m.stale) {
            cmd.clear(&self.img);
        }
        let tiles = m.todo.iter().enumerate().filter(|t| *t.1 >= 0.0);
        let tiles: Vec<[u32; 2]> = tiles.map(|(k, heal)| [k as u32, heal.to_bits()]).collect();
        if tiles.is_empty() {
            return;
        }
        let stamps: Vec<Stamp> = if x.v.stamps.is_empty() { vec![Stamp::zeroed()] } else { x.v.stamps.clone() };
        cmd.storage(&[&self.img]);
        let p = TrailPush {
            s: cmd.data(&stamps),
            tiles: cmd.data(&tiles),
            count: x.v.stamps.len() as u32,
            img: self.img.rw[0],
            at: m.at.into(),
            way: m.way.into(),
            center: m.center.into(),
            size: SIZE,
            pad: 0,
        };
        let groups = TILE as u32 / 8;
        cmd.dispatch(x.pl.get(self.pipe), &p, [tiles.len() as u32 * groups, groups, 1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        m.follow(&view(&[]), Vec3::ZERO, true, 0);
        m.follow(&view(&[]), Vec3::new(3.0, 0.0, 1.0), false, 0);
        // Außerhalb der Karte zählt nicht
        m.follow(&view(&[[90.0, 0.0]]), Vec3::ZERO, false, 0);
        assert!(m.blank);
        m.follow(&view(&[]), Vec3::ZERO, false, TRACKS_MARKS);
        assert!(!m.blank);
        assert_eq!(busy(&m), (TILES * TILES) as usize);
    }
    #[test]
    fn a_step_touches_few_tiles_twice() {
        let mut m = Map::default();
        m.follow(&view(&[]), Vec3::ZERO, true, 0);
        m.follow(&view(&[[1.0, 2.0]]), Vec3::ZERO, false, 0);
        let first = m.todo.clone();
        assert!(!m.blank && (1..=9).contains(&busy(&m)));
        m.follow(&view(&[]), Vec3::ZERO, false, 0);
        assert_eq!(m.todo, first);
        m.follow(&view(&[]), Vec3::ZERO, false, 0);
        assert_eq!(busy(&m), 0);
    }
    #[test]
    fn only_the_new_edge_is_cleared() {
        let mut m = Map::default();
        m.follow(&view(&[[0.0, 0.0]]), Vec3::ZERO, true, 0);
        m.follow(&view(&[]), Vec3::ZERO, false, 0);
        let step = SIZE / N as f32;
        m.follow(&view(&[]), Vec3::new(step * 5.0, 0.0, 0.0), false, 0);
        assert_eq!((m.way, m.at), (IVec2::new(5, 0), IVec2::new(5, 0)));
        // Der Streifen liegt dort, wo vorher der gegenüberliegende Rand war
        assert_eq!(busy(&m), TILES as usize);
        assert!(m.todo[0] >= 0.0);
        m.follow(&view(&[]), Vec3::new(-step, 0.0, 0.0), false, 0);
        assert_eq!(m.at, IVec2::new(N - 1, 0));
    }
    #[test]
    fn snow_fills_every_row_in_turn() {
        let mut m = Map::default();
        let mut v = view(&[[0.0, 0.0]]);
        v.trail_heal = 0.001;
        m.follow(&v, Vec3::ZERO, true, 0);
        v.stamps.clear();
        let mut sum = vec![0.0; TILES as usize];
        for _ in 0..600 {
            m.follow(&v, Vec3::ZERO, false, 0);
            for (r, s) in sum.iter_mut().enumerate() {
                let h = m.todo[r * TILES as usize + 60];
                assert!(h <= HEAL * 1.1);
                *s += h.max(0.0);
            }
        }
        // Zehn Sekunden, höchstens eine Runde im Verzug
        assert!(sum.iter().all(|s| (0.0094..0.0102).contains(s)), "{sum:?}");
    }
}
