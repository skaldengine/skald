use super::{
    desc::FontDesc,
    outline::{Field, Outline},
};
use crate::{Folder, files};
use anyhow::{Context, Result};
use glam::Vec2;
use skrifa::{DrawMemory, Font, GlyphId, ScalerFont};
use std::{
    collections::HashMap,
    ops::Deref,
    path::PathBuf,
    sync::{Arc, OnceLock},
};

pub struct Face {
    pub font: Font,
    px: f32,
    pub cap: f32,
}
pub struct Slot {
    path: PathBuf,
    weight: Option<f32>,
    face: OnceLock<Option<Face>>,
    spare: Option<Arc<Slot>>,
}
impl Slot {
    pub fn now(f: Face) -> Arc<Self> {
        Arc::new(Self { path: PathBuf::new(), weight: None, face: Some(f).into(), spare: None })
    }
    pub fn later(path: PathBuf, weight: Option<f32>, spare: Arc<Self>) -> Arc<Self> {
        Arc::new(Self { path, weight, face: OnceLock::new(), spare: Some(spare) })
    }
}
impl Deref for Slot {
    type Target = Face;
    fn deref(&self) -> &Face {
        let load = || {
            let f = files::read(&self.path).map_err(Into::into).and_then(|b| Face::new(b, self.weight));
            f.inspect_err(|e| log::error!("{}: {e:#}", self.path.display())).ok()
        };
        match (self.face.get_or_init(load), &self.spare) {
            (Some(f), _) => f,
            (None, Some(s)) => s,
            _ => unreachable!("only fonts that were read have no spare"),
        }
    }
}
#[derive(Default)]
pub struct Slots {
    pub list: Vec<Arc<Slot>>,
    known: HashMap<(String, Option<u32>), u16>,
}
impl Slots {
    pub fn add(&mut self, a: &Folder, d: &FontDesc, l: &[String], spare: Option<&Arc<Slot>>) -> Result<Vec<u16>> {
        let mut out = vec![];
        for f in l {
            let key = (f.clone(), d.weight.map(f32::to_bits));
            if let Some(i) = self.known.get(&key) {
                out.push(*i);
                continue;
            }
            let rel = format!("fonts/{f}");
            a.packs.allows(&rel).context("ui.toml")?;
            let p = a.raw_or_cooked(&rel);
            if !files::exists(&p) {
                log::warn!("ui.toml: the font fonts/{f} is missing");
                continue;
            }
            self.list.push(match spare {
                Some(s) => Slot::later(p, d.weight, s.clone()),
                None => Slot::now(Face::new(files::read(&p)?, d.weight).with_context(|| format!("fonts/{f}"))?),
            });
            self.known.insert(key, self.list.len() as u16 - 1);
            out.push(self.list.len() as u16 - 1);
        }
        Ok(out)
    }
}
pub const REACH: f32 = 0.32;

impl Face {
    pub fn new(data: Vec<u8>, weight: Option<f32>) -> Result<Self> {
        let f = Font::new(data, 0).context("this is not a TrueType or OpenType font")?;
        let font = weight.map_or_else(|| f.clone(), |w| f.instance_builder().variations([("wght", w)]).build());
        let px = if font.num_glyphs() > 6000 { 72.0 } else { 96.0 };
        let mut f = Self { font, px, cap: 0.7 };
        if let Some(h) = f.has('H') {
            let mut o = Outline::default();
            f.draw(h, &mut o);
            f.cap = o.top() / px;
        }
        Ok(f)
    }
    pub fn has(&self, c: char) -> Option<GlyphId> {
        self.font.charmap().map_unicode(c).filter(|g| g.to_u32() != 0)
    }
    fn draw(&self, g: GlyphId, o: &mut Outline) {
        let s = ScalerFont::force_unhinted(self.font.clone(), Some(self.px));
        if let Some(l) = s.outline(g) {
            let _ = l.draw(DrawMemory::Scratch, o);
        }
    }
    pub fn field(&self, g: u32) -> Option<Field> {
        let mut o = Outline::default();
        self.draw(GlyphId::new(g), &mut o);
        o.field(REACH * 0.5 * self.cap * self.px)
    }
    pub fn unit(&self) -> f32 {
        1.0 / (self.px * self.cap)
    }
}
impl Outline {
    pub fn top(&self) -> f32 {
        self.points().fold(Vec2::splat(1.0), |a, b| a.max(b)).y
    }
}
