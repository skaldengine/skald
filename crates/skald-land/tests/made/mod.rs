use glam::Vec2;
use skald_land::{Keep, Land, LandDesc, Sources, Use};
use std::{collections::HashMap, sync::Mutex};

#[derive(Default)]
pub struct Shelf(Mutex<HashMap<String, Vec<u8>>>);
impl Keep for Shelf {
    fn get(&self, n: &str) -> Option<Vec<u8>> {
        self.0.lock().unwrap().get(n).cloned()
    }
    fn put(&self, n: &str, b: &[u8]) {
        self.0.lock().unwrap().insert(n.into(), b.into());
    }
}
pub struct Dice(u32);
impl Dice {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    fn way(&mut self) -> Vec2 {
        Vec2::from_angle(self.next() * std::f32::consts::TAU)
    }
}
const START: &str = r#"
seed = 11
base = 60
sea = 18
horizon = 1000
[[layer]]
kind = "hills"
height = 120
[[layer]]
kind = "lake"
name = "tarn"
at = [150, 120]
depth = 6
radius = 60
[[layer]]
kind = "river"
name = "brook"
from = [-250, -380]
width = [4, 11]
[[layer]]
kind = "river"
name = "rill"
from = [330, 90]
width = [2, 4]
[[layer]]
kind = "rough"
where = { away = { road = 14 } }
[[ground]]
name = "meadow"
material = { set = "grass" }
[[ground]]
name = "gravel"
material = { set = "gravel" }
where = { near = { path = 5, river = 9 } }
[[ground]]
name = "rock"
material = { set = "rock" }
where = { slope = [32, 90], away = { road = 8 } }
"#;
pub fn text(size: f32, roads: usize, long: f32) -> String {
    let mut out = format!("size = {size}\n{START}");
    let mut dice = Dice(5);
    let mut spots = vec![Vec2::ZERO];
    for k in 0..roads {
        let mut at = if dice.next() < 0.6 {
            spots[(dice.next() * spots.len() as f32) as usize]
        } else {
            Vec2::new(dice.next() - 0.5, dice.next() - 0.5) * size * 0.9
        };
        let count = 3 + (dice.next() * 6.0) as usize;
        let mut dir = dice.way();
        let mut rows = String::new();
        for i in 0..count {
            rows.push_str(&format!("{:.1} {:.1}\n", at.x, at.y));
            spots.push((at * 10.0).round() / 10.0);
            dir = (dir + dice.way() * 0.5).normalize_or(Vec2::X);
            let next = at + dir * long / count as f32 * (0.5 + dice.next());
            at = if next.abs().max_element() < size * 0.48 { next } else { at + Vec2::new(3.0, i as f32 + 2.0) };
        }
        let more = match k % 12 {
            0 => "kind = \"path\"\npaint = \"gravel\"\n",
            1 => "kind = \"wall\"\nmaterial = \"stone\"\nwidth = 0.6\n",
            2 => "kind = \"road\"\nwidth = 11\ncamber = 5\nsurface = \"asphalt\"\nblend = 30\n",
            3 => "kind = \"road\"\nshape = 0\nsurface = \"asphalt\"\n",
            4 => "kind = \"road\"\nclosed = true\nlift = 0.1\nsurface = \"asphalt\"\n",
            _ => "kind = \"road\"\nsurface = \"asphalt\"\npaint = \"gravel\"\n",
        };
        out.push_str(&format!("[[spline]]\nname = \"way{k}\"\n{more}rows = \"\"\"\n{rows}\"\"\"\n"));
    }
    out
}
pub fn moved(text: &str, name: &str) -> String {
    let from = text.find(&format!("name = \"{name}\"\n")).unwrap();
    let rows = from + text[from..].find("rows = \"\"\"\n").unwrap() + 11;
    let end = rows + text[rows..].find('\n').unwrap();
    let mut at = text[rows..end].split(' ').map(|v| v.parse::<f32>().unwrap());
    let (x, z) = (at.next().unwrap(), at.next().unwrap());
    format!("{}{} {}{}", &text[..rows], x + 7.0, z - 5.0, &text[end..])
}
pub fn make(text: &str, keep: Option<&dyn Keep>, old: Option<&Land>) -> Land {
    let d = LandDesc::parse(&[("made.toml".into(), text.into())]).unwrap();
    Land::after(d, &Sources { read: &|n| anyhow::bail!("no file {n}"), keep }, old).unwrap()
}
pub fn lines(l: &Land) -> Vec<u32> {
    let mut v = vec![];
    for l in &l.lines {
        for s in l.way.points() {
            let (dir, up) = (s.dir.to_array(), s.up.to_array());
            v.extend(s.pos.to_array().into_iter().chain(dir).chain(up).chain([s.width, s.bank, s.curve]));
        }
        v.extend(l.bridges.iter().flatten().chain([&l.widest]));
        v.extend(l.yields.iter().map(|y| *y as f32).chain([f32::from(l.folds)]));
    }
    v.into_iter().map(f32::to_bits).collect()
}
pub fn ground(l: &Land, n: usize) -> Vec<u32> {
    let step = l.desc.size * 1.1 / n as f32;
    let wide = (0..n * n).map(|k| (Vec2::new((k % n) as f32, (k / n) as f32) + 0.5) * step - l.desc.size * 0.55);
    let on = l.lines.iter().flat_map(|l| l.way.points().step_by(23));
    let near = on.enumerate().map(|(k, s)| {
        let side = (k % 9) as f32 * 2.0 - 8.0;
        Vec2::new(s.pos.x + s.right.x * side, s.pos.z + s.right.z * side)
    });
    let one = |p: Vec2| {
        let (a, b) = (l.height(p, 0.25, Use::Walk), l.height(p, 0.25, Use::Draw));
        let paint = l.paint(p, &l.quick(p), 0.25);
        [a, b, l.height(p, 16.0, Use::Draw), l.water(p).unwrap_or(-1.0), paint[0], paint[1], paint[2]]
    };
    wide.chain(near).flat_map(one).map(f32::to_bits).collect()
}
