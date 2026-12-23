//! Eine Kachel: welches ihrer Bilder wo zu sehen ist.
use super::{
    Auto, Fill, Shape, TileDesc,
    auto::{self, cases, fits, luck, near},
    press::Press,
};
use anyhow::{Context, Result, ensure};

/// Ein Bild, das neben einer Kachel steht
#[derive(Clone, Debug)]
pub struct Deco {
    near: [u8; 2],
    at: Vec<u32>,
    pub offset: [i32; 2],
    chance: f32,
    pub front: bool,
    pub sway: f32,
}
#[derive(Clone, Debug)]
pub struct Tile {
    pub name: String,
    pub key: Option<char>,
    pub solid: Shape,
    pub one_way: bool,
    pub shadow: bool,
    pub tags: Vec<String>,
    /// Nummern der Kacheln, die dazugehören, wie bei `joins`
    pub joins: Vec<u16>,
    pub any: bool,
    auto: Auto,
    rules: Vec<([u8; 2], Vec<u32>)>,
    pub deco: Vec<Deco>,
    /// Bilder ohne Regel
    base: Vec<u32>,
    fill: Option<(Fill, u32)>,
    frames: u32,
    speed: f32,
    /// So viele Bilder weiter liegt dieselbe Kachel im nächsten Moment
    stride: u32,
}
impl Tile {
    pub(super) fn new(name: &str, d: &TileDesc, names: &[&String], p: &mut Press) -> Result<Self> {
        let mut key = d.key.chars();
        let sign = key.next();
        ensure!(key.next().is_none(), "key has to be a single sign, not '{}'", d.key);
        ensure!(sign.is_none_or(|k| !k.is_whitespace() && k != '.'), "key: space and . mean an empty place");
        ensure!(d.auto == Auto::None || d.or.is_empty(), "or only works without auto, use fill or rule");
        let first = p.out.len() as u32;
        let mut t = Self {
            name: name.into(),
            key: sign,
            solid: d.solid,
            one_way: d.one_way,
            shadow: d.shadow.unwrap_or(d.solid != Shape::None && !d.one_way),
            tags: d.tags.clone(),
            joins: vec![],
            any: d.joins.iter().any(|j| j == "*"),
            auto: d.auto,
            rules: vec![],
            deco: vec![],
            base: vec![],
            fill: None,
            frames: d.frames.max(1),
            speed: d.speed,
            stride: 0,
        };
        for j in d.joins.iter().filter(|j| *j != "*") {
            let i = names.iter().position(|n| *n == j).with_context(|| format!("joins: there is no tile '{j}'"))?;
            t.joins.push(i as u16);
        }
        for f in 0..t.frames {
            t.press(d, p, [d.step[0] * f, d.step[1] * f], f == 0)?;
            if f == 0 {
                t.stride = p.out.len() as u32 - first;
            }
        }
        Ok(t)
    }
    /// Alle Bilder eines Moments anlegen. `keep`: ihre Nummern merken
    fn press(&mut self, d: &TileDesc, p: &mut Press, by: [u32; 2], keep: bool) -> Result<()> {
        let at = |a: [u32; 2]| [a[0] + by[0], a[1] + by[1]];
        let base: Vec<u32> = match d.auto {
            Auto::None => std::iter::once(&d.at).chain(&d.or).map(|a| p.whole(at(*a))).collect::<Result<_>>()?,
            Auto::Edges => {
                (0..16).map(|i| p.whole(at([d.at[0] + i % 4, d.at[1] + i / 4]))).collect::<Result<_>>()?
            }
            Auto::Blob => {
                // Die äußerste Ecke muss es geben, dann gibt es alle
                p.whole(at([d.at[0] + 1, d.at[1] + 2])).context("auto = \"blob\" needs 2 × 3 tiles")?;
                p.out.pop();
                cases().into_iter().map(|m| p.blob(at(d.at), m)).collect()
            }
        };
        let fill = match d.fill {
            None => None,
            Some(f) => {
                let n = p.out.len() as u32;
                for i in 0..f.size[0] * f.size[1] {
                    p.whole(at([f.at[0] + i % f.size[0], f.at[1] + i / f.size[0]])).context("fill")?;
                }
                Some((f, n))
            }
        };
        let mut rules = vec![];
        for r in &d.rule {
            let list = r.at.iter().map(|a| p.whole(at(*a))).collect::<Result<Vec<_>>>().context("rule")?;
            ensure!(!list.is_empty(), "rule: at needs at least one [column, row]");
            rules.push((near(&r.near)?, list));
        }
        let mut deco = vec![];
        for o in &d.deco {
            let list = o.at.iter().map(|a| p.whole(at(*a))).collect::<Result<Vec<_>>>().context("deco")?;
            ensure!(!list.is_empty(), "deco: at needs at least one [column, row]");
            let (offset, chance, front, sway) = (o.offset, o.chance, o.front, o.sway);
            deco.push(Deco { near: near(&o.near)?, at: list, offset, chance, front, sway });
        }
        if keep {
            (self.base, self.fill, self.rules, self.deco) = (base, fill, rules, deco);
        }
        Ok(())
    }
    /// Bild an dieser Stelle der Karte. `mask`: welche Nachbarn dazugehören
    pub fn cell(&self, x: i32, y: i32, mask: u8, time: f32) -> u32 {
        let pick = |v: &[u32], salt| v[(luck(x, y, salt) * v.len() as f32) as usize % v.len()];
        let mut c = if let Some((_, list)) = self.rules.iter().find(|r| fits(r.0, mask)) {
            pick(list, 3)
        } else if let (Some((f, n)), 255) = (&self.fill, mask) {
            let [w, h] = f.size;
            if f.mix {
                n + (luck(x, y, 5) * (w * h) as f32) as u32 % (w * h)
            } else {
                n + (-y - 1).rem_euclid(h as i32) as u32 * w + x.rem_euclid(w as i32) as u32
            }
        } else {
            match self.auto {
                Auto::None => pick(&self.base, 1),
                Auto::Edges => {
                    let bit = |b: u8, v| if mask & b != 0 { v } else { 0 };
                    self.base[bit(auto::N, 1) + bit(auto::E, 2) + bit(auto::S, 4) + bit(auto::W, 8)]
                }
                Auto::Blob => {
                    let m = auto::blob(mask);
                    // Die Fälle liegen aufsteigend
                    self.base[(0..m).filter(|k| auto::blob(*k) == *k).count()]
                }
            }
        };
        c += self.moment(time) * self.stride;
        c
    }
    fn moment(&self, time: f32) -> u32 {
        if self.frames > 1 { (time * self.speed).max(0.0) as u32 % self.frames } else { 0 }
    }
    /// Was hier außerdem steht
    pub fn decos(&self, x: i32, y: i32, mask: u8, time: f32) -> impl Iterator<Item = (u32, &Deco)> {
        let late = self.moment(time) * self.stride;
        self.deco.iter().enumerate().filter_map(move |(i, d)| {
            let on = fits(d.near, mask) && luck(x, y, 11 + i as u32) < d.chance;
            let nr = (luck(x, y, 41 + i as u32) * d.at.len() as f32) as usize % d.at.len();
            on.then(|| (d.at[nr] + late, d))
        })
    }
}
