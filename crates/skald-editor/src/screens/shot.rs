use super::{
    look::{Sizer, missing, values},
    paint::{Leaf, Paper},
    replay,
    tongue::Voice,
    trial::{Deed, told},
};
use egui::{Color32, ColorImage, Context, Rect, TextureHandle, TextureOptions, pos2, vec2};
use rayon::prelude::*;
use skald_asset::Texture;
use skald_core::{assets::Assets, files, text::Kit, ui::Ui};
use skald_edit::Project;
use skald_render::View;
use skald_screen::{Frame, Screen, Size, Stage};
use std::{rc::Rc, sync::Arc};

const FINEST: u32 = 3;

struct Letters {
    px: Vec<u8>,
    size: [u32; 2],
}
impl Letters {
    fn load(a: &Assets) -> Option<Self> {
        let png = a.cook.source("font.png");
        if files::exists(&png) {
            let i = image::load_from_memory(&files::read(&png).ok()?).ok()?.to_luma8();
            return Some(Self { size: i.dimensions().into(), px: i.into_raw() });
        }
        let t = Texture::load(&a.cook.cooked.join("font.skt")).ok()?;
        Some(Self { size: [t.size[0], t.size[1]], px: t.data })
    }
}

pub struct Shown {
    pub screen: Arc<Screen>,
    pub frame: Frame,
    pub notes: Vec<Note>,
    nr: u64,
}
#[cfg(test)]
impl Shown {
    pub fn new(screen: Arc<Screen>, frame: Frame) -> Self {
        Self { screen, frame, notes: vec![], nr: 0 }
    }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Note {
    pub block: Option<String>,
    pub text: String,
}
struct Asked {
    screen: Arc<Screen>,
    voice: Voice,
    size: Size,
    trial: bool,
}
#[derive(Clone, PartialEq)]
struct Part {
    nr: u64,
    whole: [u32; 2],
    from: [i32; 2],
    size: [u32; 2],
    bright: bool,
}

#[derive(Default)]
pub struct Shot {
    read: Option<(u64, String, Result<Arc<Screen>, String>)>,
    asked: Option<Asked>,
    laid: Option<Result<Arc<Shown>, String>>,
    count: u64,
    stage: Option<Stage>,
    pub said: Vec<String>,
    letters: Option<Option<Letters>>,
    painted: Option<(Part, TextureHandle)>,
}
impl Shot {
    pub fn screen(&mut self, p: &mut Project, file: &str) -> Result<Arc<Screen>, String> {
        if let Err(e) = p.open(file) {
            return Err(format!("{e:#}"));
        }
        let at = p.revision();
        if self.read.as_ref().is_none_or(|r| r.0 != at || r.1 != file) {
            let new = p.screen(file).map_err(|e| format!("{e:#}"));
            let old = self.read.take().and_then(|r| r.2.ok());
            let new = new.map(|new| old.filter(|old| **old == new).unwrap_or_else(|| Arc::new(new)));
            self.read = Some((at, file.into(), new));
        }
        self.read.as_ref().unwrap().2.clone()
    }
    pub fn lay(
        &mut self,
        a: &Assets,
        s: &Arc<Screen>,
        voice: Voice,
        mut size: Size,
        trial: bool,
    ) -> Result<Arc<Shown>, String> {
        size.rtl = voice.kit.is_rtl();
        let as_it_is = |o: &Asked| o.voice.same(&voice) && o.size == size && o.trial == trial;
        let same = |o: &Asked| Arc::ptr_eq(&o.screen, s) && as_it_is(o);
        if !self.asked.as_ref().is_some_and(same) {
            self.count += 1;
            self.said.clear();
            let new = laid(a, s, &voice, size, trial, self.count);
            self.asked = Some(Asked { screen: s.clone(), voice, size, trial });
            let (stage, laid) = new.map_or_else(|e| (None, Err(e)), |(stage, new)| (Some(stage), Ok(Arc::new(new))));
            (self.stage, self.laid) = (stage, Some(laid));
        }
        self.laid.clone().unwrap()
    }
    pub fn shown(&self) -> Option<&Arc<Shown>> {
        self.laid.as_ref()?.as_ref().ok()
    }
    pub fn again(&mut self) {
        self.asked = None;
    }
    pub fn deed(&mut self, deed: &Deed) {
        let (Some(stage), Some(Ok(old))) = (&self.stage, &self.laid) else { return };
        let done = match deed {
            Deed::Choose(id) => stage.run(&format!("require(\"skald/ui\").focus.set({id:?})")),
            Deed::Press(action) => stage.press(action),
        };
        self.said.extend(stage.calls().iter().map(told));
        self.count += 1;
        match done.and_then(|_| stage.frame()) {
            Ok(frame) => {
                let (screen, notes) = (old.screen.clone(), old.notes.clone());
                self.laid = Some(Ok(Arc::new(Shown { screen, frame, notes, nr: self.count })));
            }
            Err(e) => self.said.push(format!("{e:#}")),
        }
    }
    pub fn picture(&mut self, ctx: &Context, a: &Assets, s: &Shown, all: Rect, area: Rect, bright: bool) -> Seen {
        let ppp = ctx.pixels_per_point();
        let whole = (all.size() * ppp).round().max(vec2(1.0, 1.0));
        let start = ((area.min.max(all.min) - all.min) * ppp).floor();
        let end = ((area.max.min(all.max) - all.min) * ppp).ceil().min(whole);
        let size = (end - start).max(vec2(0.0, 0.0));
        let part = Part {
            nr: s.nr,
            whole: [whole.x as u32, whole.y as u32],
            from: [start.x as i32, start.y as i32],
            size: [size.x as u32, size.y as u32],
            bright,
        };
        if part.size.contains(&0) {
            return None;
        }
        let kit = &self.asked.as_ref()?.voice.kit;
        let rect = Rect::from_min_size(all.min + start / ppp, size / ppp);
        if self.painted.as_ref().is_none_or(|p| p.0 != part) {
            let letters = self.letters.get_or_insert_with(|| Letters::load(a));
            let image = paint(kit, letters.as_ref(), s, &part);
            match &mut self.painted {
                Some(old) => {
                    old.1.set(image, TextureOptions::LINEAR);
                    old.0 = part;
                }
                None => self.painted = Some((part, ctx.load_texture("screen", image, TextureOptions::LINEAR))),
            }
        }
        self.painted.as_ref().map(|p| (p.1.id(), rect))
    }
}
pub type Seen = Option<(egui::TextureId, Rect)>;

fn laid(
    a: &Assets,
    s: &Arc<Screen>,
    voice: &Voice,
    size: Size,
    trial: bool,
    nr: u64,
) -> Result<(Stage, Shown), String> {
    voice.name_keys(a);
    let run = || {
        let stage = Stage::new(Rc::new(Sizer::new(voice.clone(), s)), size)?;
        if trial {
            stage.hear(s, &values(s))?
        } else {
            stage.show(s, &values(s))?
        }
        let frame = stage.frame()?;
        anyhow::Ok((stage, frame))
    };
    let (stage, frame) = run().map_err(|e| format!("{e:#}"))?;
    let block = |i: Option<usize>| i.map(|i| s.blocks[i].name.clone());
    let lacks = s.uses().into_iter().filter_map(|u| Some(Note { block: block(u.block), text: missing(a, &u)? }));
    let mut notes: Vec<Note> = lacks.collect();
    notes.extend(frame.troubles().iter().map(|t| Note { block: Some(path(&t.id)), text: t.to_string() }));
    for b in frame.blocks.iter().filter(|_| voice.kit.has_fonts()) {
        let lost: String = b.text.as_deref().map(|t| voice.kit.missing(t)).unwrap_or_default().into_iter().collect();
        if !lost.is_empty() {
            notes.push(Note { block: Some(path(&b.id)), text: format!("the fonts of the game have no '{lost}'") });
        }
    }
    notes.dedup();
    Ok((stage, Shown { screen: s.clone(), frame, notes, nr }))
}
pub fn path(id: &str) -> String {
    id.split('/').map(|part| part.split(':').next().unwrap_or(part)).collect::<Vec<_>>().join("/")
}
fn paint(kit: &Arc<Kit>, letters: Option<&Letters>, s: &Shown, part: &Part) -> ColorImage {
    let finer = 1080u32.div_ceil(part.whole[1].max(1)).clamp(1, FINEST);
    let mut ui = Ui::new(kit.clone());
    ui.begin(part.whole.map(|v| v * finer));
    replay::play(&mut ui, &s.frame.drawn);
    let mut view = View::default();
    ui.hand_over(&mut view, [0.0, 0.0, ui.width, 1080.0], 0);
    let locked: Vec<_> = view.sheets.iter().map(|s| (s, s.lock())).collect();
    let sheets = locked.iter().map(|(s, inner)| Leaf {
        px: &inner.px,
        offsets: &inner.offsets,
        size: s.size,
        bytes: s.bytes as usize,
    });
    let letters = letters.map(|l| Leaf { px: &l.px, offsets: &[0], size: l.size, bytes: 1 });
    let (items, frames, sheets) = (&ui.items[..], &view.frames[..], sheets.collect());
    let (from, size) = (part.from.map(|v| v * finer as i32), part.size.map(|v| v * finer));
    let paper = Paper { from, size, items, frames, sheets, letters };
    let px = paper.over(if part.bright { [0.62, 0.66, 0.7] } else { [0.13, 0.15, 0.18] });
    let px = shrunk(&px, size[0] as usize, finer as usize);
    ColorImage::new(part.size.map(|v| v as usize), px)
}
fn shrunk(px: &[u8], wide: usize, by: usize) -> Vec<Color32> {
    let many = (by * by) as u32;
    let block = |rows: &[u8], x: usize| {
        let all = (0..by * by).map(|i| (i / by * wide + x * by + i % by) * 4);
        let sum = all.fold([0u32; 3], |s, at| std::array::from_fn(|c| s[c] + u32::from(rows[at + c])));
        let [r, g, b] = sum.map(|v| ((v + many / 2) / many) as u8);
        Color32::from_rgb(r, g, b)
    };
    px.par_chunks_exact(wide * by * 4).flat_map_iter(|rows| (0..wide / by).map(move |x| block(rows, x))).collect()
}
pub fn place(r: [f64; 4]) -> Rect {
    Rect::from_min_size(pos2(r[0] as f32, r[1] as f32), vec2(r[2] as f32, r[3] as f32))
}

#[test]
fn four_points_become_one_of_their_mean_color() {
    let line = |a: u8, b: u8| [a, a, a, 255, b, b, b, 255, 8, 8, 8, 255, 8, 8, 8, 255];
    let px = [line(0, 100), line(100, 200)].concat();
    assert_eq!(shrunk(&px, 4, 2), [Color32::from_gray(100), Color32::from_gray(8)]);
    assert_eq!(shrunk(&px, 4, 1).len(), 8);
}
#[test]
fn an_entry_of_a_list_belongs_to_the_block_it_is_made_of() {
    assert_eq!(path("stall/things:ink/entry:2/title"), "stall/things/entry/title");
    assert_eq!(path("stall"), "stall");
}
