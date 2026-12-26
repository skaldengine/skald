use super::paint::Leaf;
use glam::Vec2;
use skald_render::UiItem;
use std::f32::consts::TAU;

type Color = [f32; 4];

pub struct Ink<'a> {
    pub leaf: Option<Leaf<'a>>,
    pub level: usize,
    pub pixel: f32,
    pub step: Vec2,
    pub pad: f32,
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mix(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn flat(c: Color, k: f32) -> Color {
    [c[0] * k, c[1] * k, c[2] * k, k]
}
fn over(a: Color, b: Color) -> Color {
    std::array::from_fn(|i| a[i] + b[i] * (1.0 - a[3]))
}
fn rounded(q: Vec2, size: Vec2, r: f32) -> f32 {
    let half = size * 0.5;
    let p = (q - half).abs() - half + r;
    p.max(Vec2::ZERO).length() + p.max_element().min(0.0) - r
}

pub fn ink(i: &UiItem, q: Vec2, by: &Ink) -> Option<Color> {
    let size = Vec2::new(i.rect[2], i.rect[3]);
    if q.min_element() < -by.pad || (q - size).max_element() > by.pad {
        return None;
    }
    let uv = |q: Vec2| {
        let (a, b) = (Vec2::new(i.uv[0], i.uv[1]), Vec2::new(i.uv[2], i.uv[3]));
        a + (b - a) * (q / size)
    };
    let w = by.pixel * 0.84;
    Some(match i.kind {
        1 | 4 => letter(i, uv(q), by)?,
        3 => ring(i, q, size),
        5 => {
            let t = by.leaf?.at::<4>(uv(q.clamp(Vec2::ZERO, size)), by.level);
            let c: Color = std::array::from_fn(|k| t[k] * i.color[k]);
            flat(c, c[3] * (1.0 - smooth(-w, w, rounded(q, size, i.radius))))
        }
        6 => {
            let a = Vec2::new(i.uv[0], i.uv[1]);
            let (b, p) = (Vec2::new(i.uv[2], i.uv[3]) - a, q - a);
            let t = (p.dot(b) / b.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let c = mix(i.color, i.color2, t);
            flat(c, c[3] * (1.0 - smooth(-w, i.soft.max(w), (p - b * t).length() - i.param)))
        }
        7 => {
            let d = rounded(q, size, i.radius);
            let mut c = i.color;
            c[3] *= 1.0 - i.param * (q.y / size.y).clamp(0.0, 1.0);
            if i.edge > 0.0 {
                c = mix(i.color2, c, 1.0 - smooth(-w, w, d + i.edge));
            }
            flat(c, c[3] * (1.0 - smooth(-w, i.soft.max(w), d)))
        }
        _ => {
            let along = if i.kind == 2 { q.y / size.y.max(1.0) } else { q.x / size.x.max(1.0) };
            let c = mix(i.color, i.color2, along.clamp(0.0, 1.0));
            flat(c, c[3] * (1.0 - smooth(-0.7, i.soft.max(0.7), rounded(q, size, i.radius))))
        }
    })
}
fn letter(i: &UiItem, uv: Vec2, by: &Ink) -> Option<Color> {
    let leaf = by.leaf?;
    let at = |uv: Vec2| leaf.at::<1>(uv, 0)[0];
    let own = at(uv);
    let change = (at(uv + Vec2::X * by.step.x) - own).abs() + (at(uv + Vec2::Y * by.step.y) - own).abs();
    let w = change.max(1e-4) * 0.7;
    let d = own + i.param;
    let front = flat(i.color, smooth(0.5 - w, 0.5 + w, d) * i.color[3]);
    let shade = smooth(0.0, 0.62, if i.kind == 1 { own } else { d });
    let shade = [0.0, 0.0, 0.0, shade * shade * i.soft * i.color[3]];
    if i.kind == 4 && i.edge > 0.0 {
        let line = smooth(0.5 - i.edge - w, 0.5 - i.edge + w, d) * i.color2[3] * i.color[3];
        return Some(over(over(front, flat(i.color2, line)), shade));
    }
    Some(over(front, shade))
}
fn ring(i: &UiItem, q: Vec2, size: Vec2) -> Color {
    let half = size * 0.5;
    let (r, inner) = ((q - half).length() / half.x, i.radius / half.x);
    let turn = ((q.x - half.x).atan2(half.y - q.y) / TAU).rem_euclid(1.0);
    let a = if turn <= i.param { smooth(1.0, 0.96, r) * smooth(inner - 0.04, inner, r) } else { 0.0 };
    flat(i.color, i.color[3] * a)
}
