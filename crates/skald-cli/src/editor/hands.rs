use super::{
    checks::{Rest, Which},
    cost::Cost,
    script::Spot,
};
use anyhow::{Context, Result, bail};
use skald_core::script::Game;
use skald_editor::{
    Shell,
    egui::{Event, Modifiers, PointerButton, Pos2, Rect, vec2},
    elements::{Element, Elements},
    keys::Chord,
    projects::Projects,
};
use std::path::{Path, PathBuf};

pub struct Hand {
    pub events: Vec<Event>,
    pub mods: Modifiers,
    pub mouse: Pos2,
    pub notes: Notes,
}
#[derive(Default)]
pub struct Notes {
    pub dir: PathBuf,
    pub accept: bool,
    pub names: Vec<(String, &'static str)>,
    pub wrong: Vec<String>,
    pub rests: Vec<Rest>,
    pub costs: Vec<Cost>,
}
impl Default for Hand {
    fn default() -> Self {
        let (mods, mouse) = (Modifiers::NONE, Pos2::new(-10.0, -10.0));
        Self { events: vec![], mods, mouse, notes: Notes::default() }
    }
}
pub fn modifiers(keys: &str) -> Result<Modifiers> {
    if keys.is_empty() {
        return Ok(Modifiers::NONE);
    }
    Ok(Chord::parse(&format!("{keys}+A")).with_context(|| format!("'{keys}' are not modifier keys"))?.mods)
}

pub trait Hands {
    fn hand(&mut self) -> &mut Hand;
    fn front(&mut self) -> Option<&mut Projects>;
    fn shell(&mut self) -> Option<&mut Shell>;
    fn game(&mut self) -> Option<&mut Game>;
    fn frames(&mut self, n: u32) -> Result<()>;
    fn settle(&mut self, most: f32) -> Result<()>;
    fn shot(&mut self, p: &Path) -> Result<()>;
    fn rest(&mut self, _seconds: f32) -> Result<Rest> {
        bail!("only a run with --no-gpu counts frames")
    }
    fn cost(&mut self, _frames: u32) -> Result<Cost> {
        bail!("a run with --no-gpu draws nothing, so it cannot say what a picture costs")
    }
}

impl dyn Hands + '_ {
    pub fn open(&mut self) -> Result<&mut Shell> {
        self.shell().context("no project is open")
    }
    pub fn find_text(&mut self, t: &str) -> Option<Rect> {
        if let Some(f) = self.front() {
            return f.find_text(t);
        }
        self.shell()?.find_text(t)
    }
    pub fn elements(&mut self) -> Elements {
        if let Some(f) = self.front() {
            return f.elements();
        }
        self.shell().map(|s| s.elements()).unwrap_or_default()
    }
    pub fn element(&mut self, n: &Which) -> Result<Element> {
        n.find(&self.elements())
    }
    pub fn spot(&mut self, s: &Spot) -> Result<Pos2> {
        Ok(match s {
            Spot::At([x, y]) => Pos2::new(*x, *y),
            Spot::View { view: [x, y] } => {
                let ed = &self.open()?.ed;
                let plays = ed.play.on() && ed.play.screen.at.is_some();
                if plays { ed.play.screen.rect } else { ed.look.rect }.lerp_inside(vec2(*x, *y))
            }
            Spot::World { world } => {
                let at = self.open()?.ed.look.world().at((*world).into());
                at.with_context(|| format!("{world:?} is behind the camera"))?
            }
            Spot::Element(n) => {
                let e = self.element(n)?;
                if !e.visible {
                    bail!("{} is not visible", n.text());
                }
                n.by.map_or(e.rect.center(), |[x, y]| e.rect.left_center() + vec2(x, y))
            }
            Spot::Text(t) => self.find_text(t).with_context(|| format!("'{t}' is not visible in the editor"))?.center(),
        })
    }
    pub fn go(&mut self, p: Pos2) -> Result<()> {
        let h = self.hand();
        h.events.push(Event::MouseMoved(p - h.mouse));
        h.mouse = p;
        h.events.push(Event::PointerMoved(p));
        self.frames(1)
    }
    pub fn press(&mut self, button: PointerButton, pressed: bool) -> Result<()> {
        let h = self.hand();
        h.events.push(Event::PointerButton { pos: h.mouse, button, pressed, modifiers: h.mods });
        self.frames(1)
    }
    pub fn click(&mut self, s: &Spot, b: PointerButton) -> Result<()> {
        let p = self.spot(s)?;
        self.go(p)?;
        self.frames(1)?;
        self.press(b, true)?;
        self.press(b, false)?;
        self.frames(3)
    }
    pub fn hold(&mut self, m: Modifiers) -> Result<()> {
        let h = self.hand();
        h.mods = m;
        h.events.push(Event::ModifiersChanged(m));
        self.frames(1)
    }
    pub fn key(&mut self, c: Chord) -> Result<()> {
        self.hold(c.mods)?;
        for pressed in [true, false] {
            let (key, modifiers) = (c.key, c.mods);
            self.hand().events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
            self.frames(1)?;
        }
        self.hold(Modifiers::NONE)?;
        self.frames(2)
    }
    pub fn drag(
        &mut self,
        [from, to]: [&Spot; 2],
        b: PointerButton,
        keys: &str,
        steps: u32,
        shot: Option<&Path>,
    ) -> Result<()> {
        let mods = modifiers(keys)?;
        let (a, z) = (self.spot(from)?, self.spot(to)?);
        self.hold(mods)?;
        self.go(a)?;
        self.frames(3)?;
        self.press(b, true)?;
        for i in 1..=steps.max(1) {
            self.go(a.lerp(z, i as f32 / steps.max(1) as f32))?;
        }
        self.frames(2)?;
        shot.map_or(Ok(()), |p| self.shot(p))?;
        self.press(b, false)?;
        self.hold(Modifiers::NONE)?;
        self.frames(3)
    }
}
