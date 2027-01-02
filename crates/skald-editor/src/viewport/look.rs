use super::{Cam, Proj, Side, flat};
use crate::{files, inside::Frame, theme::icons};
use egui::Rect;
use serde::{Deserialize, Serialize};
use skald_core::world::World;
use skald_render::Pick;
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Tool {
    Hand,
    Select,
    #[default]
    Move,
    Rotate,
    Scale,
    Rect,
    All,
    Measure,
    Brush,
    Block,
    Land,
    Tiles,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Space {
    #[default]
    World,
    Local,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Pivot {
    #[default]
    Pivot,
    Centre,
}
impl Pivot {
    pub fn other(self) -> Self {
        if self == Self::Pivot { Self::Centre } else { Self::Pivot }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shade {
    pub debug: u32,
    pub name: &'static str,
    pub icon: &'static str,
}
impl Shade {
    pub const ALL: &'static [Shade] = &[
        Shade { debug: 0, name: "Lit", icon: icons::SUN },
        Shade { debug: 4, name: "Light only", icon: icons::LIGHTBULB },
        Shade { debug: 1, name: "Base colour", icon: icons::PALETTE },
        Shade { debug: 2, name: "Normals", icon: icons::COMPASS_TOOL },
        Shade { debug: 3, name: "Roughness, metal, snow", icon: icons::CIRCLE_HALF },
        Shade { debug: 5, name: "Occlusion", icon: icons::CIRCLES_THREE },
        Shade { debug: 6, name: "Distance", icon: icons::RULER },
        Shade { debug: 7, name: "Clusters", icon: icons::POLYGON },
    ];
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Stored {
    cams: BTreeMap<String, Cam>,
    marks: BTreeMap<String, [Option<Cam>; 9]>,
    show: Show,
    tool: Tool,
    space: Space,
    pivot: Pivot,
    craft: super::craft::Set,
}
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Show {
    pub grid: bool,
    pub icons: bool,
    pub outline: bool,
    pub solid: bool,
    pub times: bool,
}
impl Default for Show {
    fn default() -> Self {
        Self { grid: true, icons: true, outline: true, solid: false, times: false }
    }
}

pub struct Look {
    pub cam: Cam,
    pub flat: bool,
    pub side: Option<Side>,
    pub debug: u32,
    pub show: Show,
    pub tool: Tool,
    pub space: Space,
    pub pivot: Pivot,
    pub follow: Option<super::align::Follow>,
    pub craft: super::craft::Set,
    pub marks: [Option<Cam>; 9],
    pub flying: bool,
    pub busy: bool,
    pub size: [u32; 2],
    pub rect: Rect,
    pub at: Option<usize>,
    pub window: usize,
    pub frame: Frame,
    pub over: Vec<Rect>,
    pub pick: Option<Pick>,
    pub framed: Option<Rect>,
    pub hint: Option<String>,
    pub goal: Option<Cam>,
    pub breath: Option<std::time::Instant>,
    pub film: Option<crate::sequence::eval::Film>,
    pub stage: Option<crate::sequence::stage::Rehearsal>,
    scene: String,
    all: Stored,
    saved: Stored,
}
impl Default for Look {
    fn default() -> Self {
        Self {
            cam: Default::default(),
            flat: false,
            side: Default::default(),
            debug: Default::default(),
            show: Default::default(),
            tool: Default::default(),
            space: Default::default(),
            pivot: Default::default(),
            follow: None,
            craft: Default::default(),
            marks: Default::default(),
            flying: Default::default(),
            busy: Default::default(),
            size: Default::default(),
            rect: Rect::ZERO,
            at: None,
            window: 0,
            frame: Default::default(),
            over: vec![],
            pick: Default::default(),
            framed: Default::default(),
            hint: Default::default(),
            goal: Default::default(),
            breath: None,
            film: None,
            stage: None,
            scene: Default::default(),
            all: Default::default(),
            saved: Default::default(),
        }
    }
}
impl Look {
    pub fn load(dir: &Path) -> Self {
        let all: Stored = files::read_json(&dir.join("views.json"));
        let stays = !matches!(all.tool, Tool::Measure | Tool::Brush | Tool::Block | Tool::Land | Tool::Tiles);
        let tool = if stays { all.tool } else { Tool::default() };
        let (show, space, pivot, craft) = (all.show, all.space, all.pivot, all.craft.clone());
        Self { show, tool, space, pivot, craft, saved: all.clone(), all, ..Default::default() }
    }
    pub fn enter(&mut self, scene: &str, w: &World) {
        let c = &w.cam;
        self.flat = w.is_flat();
        let start = if self.flat { flat::start(w) } else { Cam::looking(c.pos, c.target, c.fov.max(40.0)) };
        self.keep();
        self.scene = scene.into();
        self.cam = self.all.cams.get(scene).copied().unwrap_or(start);
        self.marks = self.all.marks.get(scene).copied().unwrap_or_default();
        self.goal = None;
        self.follow = None;
        self.own_view();
    }
    pub(crate) fn renamed(&mut self, from: &str, to: &str) {
        if let Some(c) = self.all.cams.remove(from) {
            self.all.cams.insert(to.into(), c);
        }
        if let Some(m) = self.all.marks.remove(from) {
            self.all.marks.insert(to.into(), m);
        }
        if self.scene == from {
            self.scene = to.into();
        }
    }
    fn keep(&mut self) {
        if !self.scene.is_empty() {
            self.all.cams.insert(self.scene.clone(), self.cam);
            self.all.marks.insert(self.scene.clone(), self.marks);
        }
        (self.all.show, self.all.tool, self.all.space) = (self.show, self.tool, self.space);
        self.all.pivot = self.pivot;
        self.all.craft = self.craft.clone();
    }
    pub fn store(&mut self, dir: &Path) {
        self.keep();
        if self.all != self.saved {
            if let Err(e) = files::write_json(&dir.join("views.json"), &self.all) {
                log::warn!("The cameras could not be saved: {e:#}");
            }
            self.saved = self.all.clone();
        }
    }
    pub fn view(&self) -> Cam {
        match &self.film {
            Some(f) => f.cam,
            None => self.side.map_or(self.cam, |s| s.of(&self.cam)),
        }
    }
    pub fn own_view(&mut self) {
        self.side = self.flat.then_some(Side::Front);
    }
    pub fn framed(&self, p: egui::Pos2) -> bool {
        self.framed.is_none_or(|r| r.contains(p))
    }
    pub fn proj(&self) -> Proj {
        Proj::within(&self.view(), self.rect, &self.frame)
    }
    pub fn world(&self) -> Proj {
        Proj::new(&self.view(), self.rect)
    }
    pub fn hands(&self) -> &'static [[&'static str; 2]] {
        if self.flat {
            &[
                ["Right or middle mouse", "pan"],
                ["Wheel", "zoom"],
                ["F", "focus"],
                ["W", "move"],
                ["E", "rotate"],
                ["R", "scale"],
            ]
        } else if self.flying {
            &[["WASD", "fly"], ["Q E", "down, up"], ["Shift", "faster"], ["Wheel", "changes the speed"]]
        } else {
            &[
                ["Right mouse", "fly"],
                ["Middle mouse", "pan"],
                ["Alt + left mouse", "orbit"],
                ["Wheel", "zoom"],
                ["F", "focus"],
            ]
        }
    }
}
