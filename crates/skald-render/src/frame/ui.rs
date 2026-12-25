//! Anzeigen des Spiels: Schrift, Bilder, Flächen und Ringe über dem fertigen Bild.
use super::{
    Ctx,
    pipes::{F16, overlay},
};
use crate::{Sheet, UiFrame, UiItem, View, gpu_types::FrameGpu, res::Resources};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Attach, Cmd, Image, ImageDesc, Pipe, Pipelines, vk};
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct UiPush {
    items: u64,
    frames: u64,
    f: u64,
    size: [f32; 2],
    font: u32,
    depth: u32,
}

pub struct Ui {
    pipe: Pipe,
    /// Dasselbe in ein HDR-Bild
    wide: Pipe,
    /// Bögen auf der Karte nach ihrer Kennung
    sheets: HashMap<u64, Image>,
    /// Wie lange ein Bogen schon niemand braucht, in Bildern
    idle: HashMap<u64, u32>,
}
impl Ui {
    pub fn new(pl: &mut Pipelines) -> Self {
        let mut pipe = |name, format| pl.add(overlay(name, "ui.slang", ["vs", "fs"], format));
        let (pipe, wide) = (pipe("ui", vk::Format::R8G8B8A8_UNORM), pipe("ui hdr", F16));
        Self { pipe, wide, sheets: HashMap::new(), idle: HashMap::new() }
    }
    /// Einmal je Bild vor [`Self::record`]: neue Bögen holen, alte freigeben
    pub fn renew(&mut self, cmd: &Cmd, v: &View) -> Result<()> {
        for s in &v.sheets {
            self.fetch(cmd, s)?;
        }
        if self.sheets.len() > v.sheets.len() {
            self.forget(cmd, v);
        }
        Ok(())
    }
    /// `on`: das Bild, über dem die Anzeigen liegen
    pub fn record(&self, cmd: &Cmd, x: &Ctx, font: u32, on: &Image) {
        if x.v.ui.is_empty() {
            return;
        }
        let depth = &x.t.depth[x.cur];
        if x.v.frames.iter().any(|f| f.hide > 0.0) {
            cmd.sampled(&[depth]);
        }
        let up = UiPush {
            items: self.items(cmd, x.v, x.looks[5]),
            frames: if x.v.frames.is_empty() { 0 } else { cmd.data(&x.v.frames) },
            f: x.f,
            size: x.v.part.map_or(x.t.out, |p| p.whole).map(|v| v as f32),
            font,
            depth: depth.tex,
        };
        cmd.render(&[Attach { img: on, clear: None }], None, |c| {
            c.bind(x.pl.get(if x.t.full.wide { self.wide } else { self.pipe }), &up);
            if let Some(p) = x.v.part {
                c.part_of(p.at, p.whole);
            }
            c.draw(x.v.ui.len() as u32 * 6, 1);
        });
    }
    /// Dasselbe ohne Welt dahinter, für 2D: Nichts kann eine Anzeige verdecken
    pub fn over(&self, cmd: &Cmd, pl: &Pipelines, v: &View, (font, f): (u32, u64), on: &Image, wide: bool) {
        if v.ui.is_empty() {
            return;
        }
        let frames: Vec<_> = v.frames.iter().map(|f| UiFrame { hide: 0.0, ..*f }).collect();
        let up = UiPush {
            items: self.items(cmd, v, 0),
            frames: if frames.is_empty() { 0 } else { cmd.data(&frames) },
            f,
            size: [on.w() as f32, on.h() as f32],
            font,
            depth: 0,
        };
        cmd.render(&[Attach { img: on, clear: None }], None, |c| {
            c.bind(pl.get(if wide { self.wide } else { self.pipe }), &up);
            c.draw(v.ui.len() as u32 * 6, 1);
        });
    }
    /// Einen Bogen auf die Karte bringen oder nachtragen, was sich an ihm geändert hat
    fn fetch(&mut self, cmd: &Cmd, s: &Sheet) -> Result<()> {
        let mut i = s.lock();
        let Some(img) = self.sheets.get(&s.id) else {
            let format = if s.bytes == 1 { vk::Format::R8_UNORM } else { vk::Format::R8G8B8A8_UNORM };
            let d = ImageDesc::d2("sheet", format, s.size[0], s.size[1]).mips(i.offsets.len() as u32);
            let img = cmd.gpu.image(&d)?;
            cmd.gpu.fill_image(&img, &i.px, &i.offsets)?;
            i.changes();
            cmd.sampled(&[&img]);
            self.sheets.insert(s.id, img);
            return Ok(());
        };
        let todo = i.changes();
        let (w, b) = (s.size[0] as usize, s.bytes as usize);
        for at in &todo {
            let row = |y: u32| {
                let o = ((at[1] + y) as usize * w + at[0] as usize) * b;
                &i.px[o..o + at[2] as usize * b]
            };
            let part: Vec<u8> = (0..at[3]).flat_map(|y| row(y).iter().copied()).collect();
            cmd.patch_image(img, *at, &part);
        }
        if !todo.is_empty() {
            cmd.sampled(&[img]);
        }
        Ok(())
    }
    /// Bögen freigeben, die seit zehn Sekunden niemand zeigt: alte Vorschaubilder, neu geladene Bilder
    fn forget(&mut self, cmd: &Cmd, v: &View) {
        let used = |id: &u64| v.sheets.iter().any(|s| s.id == *id);
        let ids: Vec<u64> = self.sheets.keys().copied().collect();
        for id in ids {
            let n = self.idle.entry(id).or_default();
            *n = if used(&id) { 0 } else { *n + 1 };
            if *n > 600 {
                self.idle.remove(&id);
                self.sheets.remove(&id).into_iter().for_each(|i| cmd.gpu.destroy_image(i));
            }
        }
    }
    /// Aus der Stelle in `View::sheets` wird die Nummer des Bildes auf der Karte, aus der in `View::ui_looks` eine Zeile
    /// der Tabelle, in der sie bei `own` beginnen
    fn items(&self, cmd: &Cmd, v: &View, own: u32) -> u64 {
        let ids: Vec<u32> = v.sheets.iter().map(|s| self.sheets.get(&s.id).map_or(0, |i| i.tex)).collect();
        if ids.is_empty() && v.ui_looks.is_empty() {
            return cmd.data(&v.ui);
        }
        let sheet = |i: &UiItem| if i.sheet == 0 { 0 } else { ids[i.sheet as usize - 1] };
        let put = |i: &UiItem| UiItem { sheet: sheet(i), own: own + i.own, ..*i };
        cmd.data(&v.ui.iter().map(put).collect::<Vec<_>>())
    }
}
/// Rahmendaten für 2D, in denen nur steht, was ein Shader des Spiels in der Oberfläche liest. 0: Keiner ist zu sehen
pub(crate) fn alone(cmd: &Cmd, res: &Resources, v: &View) -> u64 {
    if v.ui_looks.is_empty() {
        return 0;
    }
    let own = cmd.data(&res.only_ui(v));
    cmd.data(&[FrameGpu { own, time: v.time, ..Zeroable::zeroed() }])
}
