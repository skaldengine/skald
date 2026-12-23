//! Was an Kacheln fest ist: große Kästen statt vieler kleiner, und der saubere Umriss für Schatten.
use super::{TileMap, cells};
use crate::solid::{Form, Solid};
use anyhow::{Result, bail};
use glam::Vec2;
use serde::{Deserialize, Deserializer, de::Error};

/// Form einer festen Kachel
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shape {
    #[default]
    None,
    Full,
    /// Boden schräg: Höhe links und rechts, 0 bis 1
    Slope(f32, f32),
}
impl<'de> Deserialize<'de> for Shape {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Any {
            Is(bool),
            Word(String),
            Heights([f32; 2]),
        }
        let bad = "solid is true, false, \"/\", \"\\\\\" or the heights of the floor at both sides, [0, 0.5]";
        Ok(match Any::deserialize(d).map_err(|_| D::Error::custom(bad))? {
            Any::Is(true) => Shape::Full,
            Any::Is(false) => Shape::None,
            Any::Word(w) if w == "/" => Shape::Slope(0.0, 1.0),
            Any::Word(w) if w == "\\" => Shape::Slope(1.0, 0.0),
            Any::Heights([l, r]) if (0.0..=1.0).contains(&l) && (0.0..=1.0).contains(&r) => {
                match l >= 1.0 && r >= 1.0 {
                    true => Shape::Full,
                    false => Shape::Slope(l, r),
                }
            }
            _ => return Err(D::Error::custom(bad)),
        })
    }
}
impl Shape {
    /// Wie hoch die Seite links und rechts zugestellt ist
    fn sides(self) -> [f32; 2] {
        match self {
            Shape::None => [0.0; 2],
            Shape::Full => [1.0; 2],
            Shape::Slope(l, r) => [l, r],
        }
    }
    /// Aus `skald inspect` und Tiled
    pub fn parse(t: &str) -> Result<Self> {
        Ok(match t {
            "" | "false" => Shape::None,
            "true" | "box" => Shape::Full,
            "/" => Shape::Slope(0.0, 1.0),
            "\\" => Shape::Slope(1.0, 0.0),
            o => bail!("solid: '{o}' is neither true nor / nor \\"),
        })
    }
}

/// Feste Flächen in Metern. Volle Kacheln werden zu möglichst großen Kästen
pub fn solids(m: &TileMap) -> Vec<Solid> {
    if !m.grid.is_square() {
        return cells::solids(m);
    }
    let k = m.grid.cell;
    let at = |x: i32, y: i32| m.pos + Vec2::new(x as f32, y as f32) * k;
    let mut out = vec![];
    for one_way in [false, true] {
        let full = |x, y| m.solid(x, y).is_some_and(|(s, o)| s == Shape::Full && o == one_way);
        let mut used = vec![false; (m.w * m.h) as usize];
        for y in 0..m.h as i32 {
            for x in 0..m.w as i32 {
                let slot = |x: i32, y: i32| (y * m.w as i32 + x) as usize;
                if used[slot(x, y)] || !full(x, y) {
                    continue;
                }
                let free =
                    |x: i32, y: i32, used: &[bool]| x < m.w as i32 && y < m.h as i32 && full(x, y) && !used[slot(x, y)];
                let (mut w, mut h) = (1, 1);
                while free(x + w, y, &used) {
                    w += 1;
                }
                // Dünne Böden bleiben einzelne Reihen: Jede trägt für sich
                while !one_way && (x..x + w).all(|i| free(i, y + h, &used)) {
                    h += 1;
                }
                (y..y + h).for_each(|j| (x..x + w).for_each(|i| used[slot(i, j)] = true));
                out.push(Solid { one_way, ..Solid::rect(at(x, y), at(x + w, y + h)) });
            }
        }
    }
    for y in 0..m.h as i32 {
        for x in 0..m.w as i32 {
            if let Some((Shape::Slope(l, r), one_way)) = m.solid(x, y) {
                let form = Form::Slope(l * k.y, r * k.y);
                out.push(Solid { form, one_way, ..Solid::rect(at(x, y), at(x + 1, y + 1)) });
            }
        }
    }
    out
}

/// Kante des Umrisses
pub type Edge = [Vec2; 2];
/// Umriss aller Kacheln, die Schatten werfen. Was gerade weitergeht, ist eine einzige Kante
pub fn edges(m: &TileMap) -> Vec<Edge> {
    if !m.grid.is_square() {
        return cells::edges(m);
    }
    let k = m.grid.cell;
    let at = |x: i32, y: f32| m.pos + Vec2::new(x as f32, y) * k;
    let shape = |x, y| m.shade(x, y);
    let (w, h) = (m.w as i32, m.h as i32);
    let mut out: Vec<Edge> = vec![];
    // Waagerechte Kanten: oben zu, darüber nichts, oder umgekehrt
    for y in 0..=h {
        let mut from = None;
        for x in 0..=w {
            let below = shape(x, y - 1) == Shape::Full;
            let above = shape(x, y) != Shape::None;
            let on = x < w && below != above;
            match (on, from) {
                (true, None) => from = Some(x),
                (false, Some(a)) => {
                    out.push([at(a, y as f32), at(x, y as f32)]);
                    from = None;
                }
                _ => {}
            }
        }
    }
    // Senkrechte: dort, wo eine Seite höher zugestellt ist als die andere
    for x in 0..=w {
        let mut from: Option<(f32, f32)> = None;
        for y in 0..=h {
            let (l, r) = (shape(x - 1, y).sides()[1], shape(x, y).sides()[0]);
            let now = (l != r && y < h).then(|| (y as f32 + l.min(r), y as f32 + l.max(r)));
            from = match (from, now) {
                (Some(a), Some(b)) if a.1 == b.0 => Some((a.0, b.1)),
                (Some(a), b) => {
                    out.push([at(x, a.0), at(x, a.1)]);
                    b
                }
                (None, b) => b,
            };
        }
        out.extend(from.map(|a| [at(x, a.0), at(x, a.1)]));
    }
    for y in 0..h {
        for x in 0..w {
            if let Shape::Slope(l, r) = shape(x, y) {
                out.push([at(x, y as f32 + l), at(x + 1, y as f32 + r)]);
            }
        }
    }
    out
}
/// Feste Flächen als Dreiecke. Für das Licht zuerst [`TileMap::shades`]
pub fn triangles(m: &TileMap) -> Vec<Vec2> {
    if !m.grid.is_square() {
        return cells::triangles(m);
    }
    let quad = |a: Vec2, b: Vec2, l: f32, r: f32| {
        let (p, q) = (Vec2::new(a.x, a.y + l), Vec2::new(b.x, a.y + r));
        [a, Vec2::new(b.x, a.y), q, a, q, p]
    };
    let one = |s: Solid| match s.form {
        Form::Box | Form::Cut(..) => quad(s.min, s.max, s.max.y - s.min.y, s.max.y - s.min.y),
        Form::Slope(l, r) => quad(s.min, s.max, l, r),
    };
    solids(m).into_iter().flat_map(one).collect()
}
