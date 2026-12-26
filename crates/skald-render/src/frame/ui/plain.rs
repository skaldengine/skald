use crate::{
    UiFrame, UiItem, View,
    frame::pipes::{F16, overlay},
};
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Cmd, Image, Pipe, Pipelines, vk};
use std::sync::Once;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    corners: u64,
    tex: u32,
    pad: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
struct Corner {
    pos: [f32; 4],
    q: [f32; 2],
    uv: [f32; 2],
    clip: [f32; 4],
    color: [f32; 4],
    color2: [f32; 4],
    shape: [f32; 4],
    ends: [f32; 4],
    more: [f32; 3],
    scale: [f32; 2],
}
const FONT: u32 = 1;
const VERTICAL: u32 = 2;
const LETTER: u32 = 4;
const PICTURE: u32 = 5;
const OWN: u32 = 8;
const FILE: &str = "ui_plain.slang";
const STEPS: [([&str; 2], &str); 7] = [
    (["ui plain", "ui plain hdr"], "fs_plain"),
    (["ui ring", "ui ring hdr"], "fs_ring"),
    (["ui font", "ui font hdr"], "fs_font"),
    (["ui letter", "ui letter hdr"], "fs_letter"),
    (["ui picture", "ui picture hdr"], "fs_picture"),
    (["ui stroke", "ui stroke hdr"], "fs_stroke"),
    (["ui box", "ui box hdr"], "fs_box"),
];
fn step(kind: u32) -> usize {
    match kind {
        3 => 1,
        FONT => 2,
        LETTER => 3,
        PICTURE => 4,
        6 => 5,
        7 => 6,
        _ => 0,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Run {
    step: usize,
    tex: u32,
    first: u32,
    count: u32,
}
pub struct Plain {
    pipes: [[Pipe; 2]; STEPS.len()],
}
impl Plain {
    pub fn new(pl: &mut Pipelines, used: bool) -> Self {
        let pipes = STEPS.map(|(names, entry)| {
            [(names[0], vk::Format::R8G8B8A8_UNORM), (names[1], F16)].map(|(name, format)| {
                let d = overlay(name, FILE, ["vs", entry], format);
                if used { pl.add(d) } else { pl.later(d) }
            })
        });
        Self { pipes }
    }
    pub fn draw(
        &self,
        cmd: &Cmd,
        pl: &Pipelines,
        v: &View,
        tex: &dyn Fn(&UiItem) -> u32,
        (on, size): (&Image, [f32; 2]),
    ) {
        if v.ui.iter().any(|i| i.kind == OWN) {
            static SAID: Once = Once::new();
            SAID.call_once(|| {
                log::warn!("This graphics card draws menus in a plain way, without shaders of the game.")
            });
        }
        let (corners, runs) = cut(v, size, tex);
        if runs.is_empty() {
            return;
        }
        let at = cmd.data(&corners);
        let wide = (on.format == F16) as usize;
        cmd.render(&[Attach { img: on, clear: None }], None, |c| {
            if let Some(p) = v.part {
                c.part_of(p.at, p.whole);
            }
            for r in &runs {
                let corners = at + r.first as u64 * 4 * size_of::<Corner>() as u64;
                c.bind(pl.get(self.pipes[r.step][wide]), &Push { corners, tex: r.tex, pad: 0 });
                c.draw(r.count * 6, 1);
            }
        });
    }
}

fn cut(v: &View, size: [f32; 2], tex: &dyn Fn(&UiItem) -> u32) -> (Vec<Corner>, Vec<Run>) {
    let (mut corners, mut runs) = (Vec::with_capacity(v.ui.len() * 4), Vec::<Run>::new());
    for i in v.ui.iter().filter(|i| i.kind != OWN) {
        let (step, textured) = (step(i.kind), matches!(i.kind, FONT | LETTER | PICTURE));
        let tex = if textured { tex(i) } else { 0 };
        if textured && tex == 0 {
            continue;
        }
        let frame = i.frame.checked_sub(1).and_then(|f| v.frames.get(f as usize));
        let sheet = i.sheet.checked_sub(1).and_then(|s| v.sheets.get(s as usize));
        let first = corners.len() as u32 / 4;
        corners.extend(corners_of(i, frame, sheet.map(|s| s.size.map(|v| v as f32)), size));
        match runs.last_mut() {
            Some(r) if (r.step, r.tex) == (step, tex) => r.count += 1,
            _ => runs.push(Run { step, tex, first, count: 1 }),
        }
    }
    (corners, runs)
}
fn corners_of(i: &UiItem, frame: Option<&UiFrame>, sheet: Option<[f32; 2]>, size: [f32; 2]) -> [Corner; 4] {
    let whole = matches!(i.kind, FONT | LETTER);
    let [x, y, w, h] = i.rect;
    let pad = if whole { 0.0 } else { i.soft + 1.0 };
    [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|k| {
        let inner = [k[0] * (w + pad * 2.0) - pad, k[1] * (h + pad * 2.0) - pad];
        let p = [x + inner[0], y + inner[1]];
        let (pos, near) = placed(p, frame, size);
        let share = [inner[0] / w.max(1e-6), inner[1] / h.max(1e-6)];
        let uv = match i.kind {
            FONT | LETTER | PICTURE => [0, 1].map(|n| i.uv[n] + (i.uv[n + 2] - i.uv[n]) * share[n]),
            VERTICAL => [inner[1] / h.max(1.0), 0.0],
            _ => [inner[0] / w.max(1.0), 0.0],
        };
        let texels = sheet.map_or(1.0, |s| {
            let along = |n: usize| (i.uv[n + 2] - i.uv[n]).abs() * s[n] / i.rect[n + 2].max(1e-6);
            along(0).max(along(1))
        });
        let c = frame.map_or([-1e9, -1e9, 1e9, 1e9], |f| f.clip);
        Corner {
            pos,
            q: if whole { k } else { inner },
            uv,
            clip: [p[0] - c[0], p[1] - c[1], c[2] - p[0], c[3] - p[1]],
            color: i.color,
            color2: i.color2,
            shape: [w, h, i.radius, i.soft],
            ends: i.uv,
            more: [i.param, i.edge, frame.map_or(1.0, |f| f.alpha)],
            scale: [near, (texels * near).max(1.0).log2()],
        }
    })
}
fn placed(p: [f32; 2], frame: Option<&UiFrame>, size: [f32; 2]) -> ([f32; 4], f32) {
    let Some(f) = frame else { return ([p[0] / size[0] * 2.0 - 1.0, p[1] / size[1] * 2.0 - 1.0, 0.0, 1.0], 1.0) };
    let [x, y, z] = f.m.map(|m| m[0] * p[0] + m[1] * p[1] + m[2]);
    let pos = [x / size[0] * 2.0 - z, y / size[1] * 2.0 - z, 0.0, z];
    let turn = |top: f32, row: usize, n: usize| (f.m[row][n] * z - top * f.m[2][n]) / (z * z);
    let [a, b, c, d] = [turn(x, 0, 0), turn(x, 0, 1), turn(y, 1, 0), turn(y, 1, 1)];
    let near = (d.hypot(c) + b.hypot(a)) * 0.5 / (a * d - b * c).abs();
    (pos, if z > 0.0 && near.is_finite() { near.clamp(1e-4, 1e4) } else { 1.0 })
}

#[cfg(test)]
mod tests;
