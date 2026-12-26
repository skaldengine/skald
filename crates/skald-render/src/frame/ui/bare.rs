use super::{
    FONT, Font, LETTER, OWN, PICTURE, Sheets, Source, VERTICAL,
    place::{Place, mix},
};
use crate::{
    UiFrame, UiItem, View,
    frame::pipes::{F16, overlay},
};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Cmd, Image, Pipe, Pipelines, vk};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    vertices: u64,
    tex: u32,
    pad: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub(super) struct Vertex {
    pub pos: [f32; 4],
    pub color: [f32; 4],
    pub uv: [f32; 4],
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Fill {
    Color,
    Letter,
    Picture,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Run {
    pub fill: Fill,
    pub from: Option<Source>,
    pub first: u32,
    pub count: u32,
}
const BLUR: f32 = 4.0;
const STEPS: [([&str; 2], &str); 3] = [
    (["ui bare", "ui bare hdr"], "fs_color"),
    (["ui bare letter", "ui bare letter hdr"], "fs_letter"),
    (["ui bare picture", "ui bare picture hdr"], "fs_picture"),
];

pub struct Bare {
    pipes: [[Pipe; 2]; STEPS.len()],
}
impl Bare {
    pub fn new(pl: &mut Pipelines, used: bool) -> Self {
        let pipes = STEPS.map(|(names, entry)| {
            [(names[0], vk::Format::R8G8B8A8_UNORM), (names[1], F16)].map(|(name, format)| {
                let d = overlay(name, "ui_bare.slang", ["vs", entry], format);
                if used { pl.add(d) } else { pl.later(d) }
            })
        });
        Self { pipes }
    }
    pub fn draw(&self, cmd: &Cmd, pl: &Pipelines, v: &View, (sheets, font): (&Sheets, Font), on: (&Image, [f32; 2])) {
        let (vertices, runs) = cut(v, on.1);
        if runs.is_empty() {
            return;
        }
        let (at, wide) = (cmd.data(&vertices), (on.0.format == F16) as usize);
        cmd.render(&[Attach { img: on.0, clear: None }], None, |c| {
            if let Some(p) = v.part {
                c.part_of(p.at, p.whole);
            }
            for r in &runs {
                let tex = r.from.map_or(0, |l| sheets.tex(v, l, font));
                if r.from.is_some() && tex == 0 {
                    continue;
                }
                let vertices = at + r.first as u64 * size_of::<Vertex>() as u64;
                c.bind(pl.get(self.pipes[r.fill as usize][wide]), &Push { vertices, tex, pad: 0 });
                c.draw(r.count, 1);
            }
        });
    }
}

pub(super) fn cut(v: &View, size: [f32; 2]) -> (Vec<Vertex>, Vec<Run>) {
    let mut all = Shapes::default();
    for i in v.ui.iter().filter(|i| i.kind != OWN) {
        let frame = i.frame.checked_sub(1).and_then(|f| v.frames.get(f as usize));
        all.item(i, frame, size);
    }
    (all.vertices, all.runs)
}
struct Shade {
    from: [f32; 4],
    to: [f32; 4],
    down: bool,
}
impl Shade {
    fn one(c: [f32; 4]) -> Self {
        Self { from: c, to: c, down: false }
    }
    fn at(&self, [s, t]: [f32; 2]) -> [f32; 4] {
        mix(self.from, self.to, if self.down { t } else { s }.clamp(0.0, 1.0))
    }
}
fn times(c: [f32; 4], k: f32) -> [f32; 4] {
    [c[0], c[1], c[2], c[3] * k]
}
#[derive(Default)]
struct Shapes {
    vertices: Vec<Vertex>,
    runs: Vec<Run>,
}
impl Shapes {
    fn item(&mut self, i: &UiItem, frame: Option<&UiFrame>, size: [f32; 2]) {
        let to = Place { frame, size };
        let [x, y, w, h] = i.rect;
        let whole = [x, y, x + w, y + h];
        match i.kind {
            FONT | LETTER => self.letter(i, &to, whole),
            PICTURE => {
                self.run(Fill::Picture, Some(Source::Sheet(i.sheet)));
                self.quad(&to, whole, i.uv, &Shade::one(i.color), [0.0; 2]);
            }
            3 => self.ring(i, &to),
            6 => self.stroke(i, &to),
            7 => {
                self.run(Fill::Color, None);
                let below = Shade { from: i.color, to: times(i.color, 1.0 - i.param), down: true };
                let e = i.edge.clamp(0.0, w.min(h) * 0.5);
                let [l, t, r, b] = [x + e, y + e, x + w - e, y + h - e];
                self.quad(&to, [l, t, r, b], [0.0; 4], &below, [0.0; 2]);
                for side in [[x, y, x + w, t], [x, b, x + w, y + h], [x, t, l, b], [r, t, x + w, b]] {
                    self.quad(&to, side, [0.0; 4], &Shade::one(i.color2), [0.0; 2]);
                }
            }
            _ => {
                self.run(Fill::Color, None);
                let k = if i.soft > BLUR { 0.5 } else { 1.0 };
                let shade = Shade { from: times(i.color, k), to: times(i.color2, k), down: i.kind == VERTICAL };
                self.quad(&to, whole, [0.0; 4], &shade, [0.0; 2]);
            }
        }
    }
    fn letter(&mut self, i: &UiItem, to: &Place, whole: [f32; 4]) {
        self.run(Fill::Letter, Some(if i.kind == FONT { Source::Font } else { Source::Sheet(i.sheet) }));
        let near = to.put([i.rect[0], i.rect[1]]).1;
        let width = (near * i.radius * 0.7).clamp(1e-4, (0.5 - i.edge - i.param).max(0.05));
        let middle = 0.5 - i.param;
        if i.soft > 0.0 {
            let dark = [0.0, 0.0, 0.0, i.soft * i.color[3]];
            self.quad(to, whole, i.uv, &Shade::one(dark), [0.38 - i.param, 0.24]);
        }
        if i.edge > 0.0 {
            self.quad(to, whole, i.uv, &Shade::one(times(i.color2, i.color[3])), [middle - i.edge, width]);
        }
        self.quad(to, whole, i.uv, &Shade::one(i.color), [middle, width]);
    }
    fn stroke(&mut self, i: &UiItem, to: &Place) {
        self.run(Fill::Color, None);
        let [ax, ay, bx, by] = i.uv;
        let long = (bx - ax).hypot(by - ay).max(1e-6);
        let side = [-(by - ay) / long * i.param.max(0.5), (bx - ax) / long * i.param.max(0.5)];
        let p = |x: f32, y: f32, k: f32| [i.rect[0] + x + side[0] * k, i.rect[1] + y + side[1] * k];
        let four = [(p(ax, ay, 1.0), i.color), (p(bx, by, 1.0), i.color2), (p(bx, by, -1.0), i.color2)];
        self.four(to, [four[0], four[1], four[2], (p(ax, ay, -1.0), i.color)].map(|(p, c)| (p, c, [0.0; 4])));
    }
    fn ring(&mut self, i: &UiItem, to: &Place) {
        self.run(Fill::Color, None);
        let share = i.param.clamp(0.0, 1.0);
        let (count, out) = ((share * 48.0).ceil() as u32, i.rect[2] * 0.5);
        let at = |n: u32, r: f32| {
            let (sin, cos) = (n as f32 / count as f32 * share * std::f32::consts::TAU).sin_cos();
            ([i.rect[0] + out + sin * r, i.rect[1] + i.rect[3] * 0.5 - cos * r], i.color, [0.0; 4])
        };
        for n in 0..count {
            self.four(to, [at(n, i.radius), at(n, out), at(n + 1, out), at(n + 1, i.radius)]);
        }
    }
    fn run(&mut self, fill: Fill, from: Option<Source>) {
        if self.runs.last().is_none_or(|r| (r.fill, r.from) != (fill, from)) {
            self.runs.push(Run { fill, from, first: self.vertices.len() as u32, count: 0 });
        }
    }
    fn quad(&mut self, to: &Place, r: [f32; 4], uv: [f32; 4], shade: &Shade, edge: [f32; 2]) {
        let c = to.frame.map_or(r, |f| f.clip);
        let cut = [r[0].max(c[0]), r[1].max(c[1]), r[2].min(c[2]), r[3].min(c[3])];
        if cut[0] >= cut[2] || cut[1] >= cut[3] {
            return;
        }
        self.four(
            to,
            [[0, 1], [2, 1], [2, 3], [0, 3]].map(|[x, y]| {
                let p = [cut[x], cut[y]];
                let s = [0, 1].map(|n| (p[n] - r[n]) / (r[n + 2] - r[n]));
                let [u, v] = [0, 1].map(|n| uv[n] + (uv[n + 2] - uv[n]) * s[n]);
                (p, shade.at(s), [u, v, edge[0], edge[1]])
            }),
        );
    }
    fn four(&mut self, to: &Place, all: [([f32; 2], [f32; 4], [f32; 4]); 4]) {
        let fade = to.frame.map_or(1.0, |f| f.alpha);
        let four = all.map(|(p, c, uv)| {
            let a = c[3] * fade;
            Vertex { pos: to.put(p).0, color: [c[0] * a, c[1] * a, c[2] * a, a], uv }
        });
        self.vertices.extend([0, 1, 2, 0, 2, 3].map(|n| four[n]));
        if let Some(r) = self.runs.last_mut() {
            r.count += 6;
        }
    }
}

#[cfg(test)]
mod tests;
