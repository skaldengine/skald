use crate::{Sheet, UiFrame, UiItem, View, frame::ui::UiPush};
use anyhow::Result;
use skald_draw::{Blend, Draw, Format, Go, Pass, Plan, Step, Target};
use skald_wgpu::{Bound, Card, Frame, Image, Shaders, Steps, Stroke, raw, wgpu::TextureUsages};
use std::collections::HashMap;

const KEEP: u32 = 600;

pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<UiPush>("ui");
    let (font, image) = (p.image("font", Format::R8), p.image("picture", Format::Rgba8));
    let draw = Draw::new("ui", "ui.slang", ["vs", "fs"]).blend(Blend::Premul).sheets(1);
    p.step(Step::raster(&[Target { image, clear: None }], None, &[draw]).reads(&[font]));
    p.done()
}

pub(super) fn runs(items: &[UiItem]) -> Vec<(u32, u32, u32)> {
    let mut all: Vec<(u32, u32, u32)> = vec![];
    for (n, i) in items.iter().enumerate() {
        match all.last_mut() {
            Some((_, count, sheet)) if i.sheet == 0 || *sheet == 0 || i.sheet == *sheet => {
                *count += 1;
                *sheet = i.sheet.max(*sheet);
            }
            _ => all.push((n as u32, 1, i.sheet)),
        }
    }
    all
}

pub struct Ui {
    steps: Steps,
    sheets: HashMap<u64, (Image, u32)>,
}
impl Ui {
    pub fn new(card: &Card, shaders: &Shaders) -> Result<Self> {
        Ok(Self { steps: Steps::new(card, shaders, pass()?)?, sheets: HashMap::new() })
    }
    pub fn over(&mut self, f: &mut Frame, v: &View, font: &Image, on: &Image) {
        let card = f.card;
        v.sheets.iter().for_each(|s| self.fetch(card, s));
        self.sheets.retain(|_, s| {
            s.1 += 1;
            s.1 < KEEP
        });
        if v.ui.is_empty() {
            return;
        }
        let frames: Vec<_> = v.frames.iter().map(|f| UiFrame { hide: 0.0, ..*f }).collect();
        let frames = if frames.is_empty() { 0 } else { f.data(&frames) };
        let (items, size) = (f.data(&v.ui), on.size.map(|s| s as f32));
        let stroke = |(first, count, sheet): (u32, u32, u32)| {
            let sheet = sheet.checked_sub(1).and_then(|s| v.sheets.get(s as usize));
            let sheet = sheet.and_then(|s| self.sheets.get(&s.id)).map_or(&card.blank, |s| &s.0);
            let items = items + first as u64 * size_of::<UiItem>() as u64;
            Stroke {
                draw: 0,
                go: Go::Draw { corners: count * 6, copies: 1 },
                values: UiPush { items, frames, f: 0, size, font: 0, depth: 0 },
                sheets: vec![sheet],
            }
        };
        let strokes: Vec<_> = runs(&v.ui).into_iter().map(stroke).collect();
        self.steps.paint(f, 0, &Bound { buffers: &[], images: &[font, on] }, false, &strokes);
    }
    fn fetch(&mut self, card: &Card, s: &Sheet) {
        let mut i = s.lock();
        if let Some((image, idle)) = self.sheets.get_mut(&s.id) {
            *idle = 0;
            let (w, b) = (s.size[0] as usize, s.bytes as usize);
            for at in i.changes() {
                let row = |y: u32| {
                    let o = ((at[1] + y) as usize * w + at[0] as usize) * b;
                    &i.px[o..o + at[2] as usize * b]
                };
                let part: Vec<u8> = (0..at[3]).flat_map(|y| row(y).iter().copied()).collect();
                card.patch(image, at, &part);
            }
            return;
        }
        let format = raw(if s.bytes == 1 { Format::R8 } else { Format::Rgba8 });
        let image = card.image("sheet", format, s.size, i.offsets.len() as u32, TextureUsages::empty());
        card.fill(&image, &i.px, &i.offsets);
        i.changes();
        self.sheets.insert(s.id, (image, 0));
    }
}
