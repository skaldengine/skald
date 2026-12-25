//! Zustand des Bildbereichs: Kamera, Werkzeug, was angezeigt wird. Wird je Szene gemerkt.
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
    /// Strecken und Winkel messen
    Measure,
    /// Modelle verteilen
    Brush,
    /// Einfache Körper aufziehen
    Block,
    /// Höhe, Boden und Bewuchs einer Landschaft malen
    Land,
    /// Kacheln einer 2D-Szene malen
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
/// Kontrollansichten des Renderers, Nummer wie bei `skald look --debug`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shade {
    pub debug: u32,
    pub name: &'static str,
    pub icon: &'static str,
}
impl Shade {
    pub const ALL: &'static [Shade] = &[
        Shade { debug: 0, name: "Lit", icon: icons::SUN },
        Shade { debug: 4, name: "Lighting only", icon: icons::LIGHTBULB },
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
/// Was über dem Bild liegt
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Show {
    pub grid: bool,
    pub icons: bool,
    pub outline: bool,
    /// Was in einer 2D-Szene fest ist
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
    /// Eine 2D-Szene: immer gerade von vorn
    pub flat: bool,
    /// Ansicht von der Seite statt mit Fluchtpunkt
    pub side: Option<Side>,
    pub debug: u32,
    pub show: Show,
    pub tool: Tool,
    pub space: Space,
    pub pivot: Pivot,
    pub follow: Option<super::align::Follow>,
    /// Einstellungen von Pinsel und Körpern
    pub craft: super::craft::Set,
    pub marks: [Option<Cam>; 9],
    /// Rechte Maustaste gedrückt: WASD fliegt
    pub flying: bool,
    /// Gerade wird gezogen: Escape bricht das ab und gilt nicht als Befehl
    pub busy: bool,
    /// Gewünschte Größe des Spielbildes in Pixeln
    pub size: [u32; 2],
    /// Fläche des Bildes im Fenster
    pub rect: Rect,
    /// Achsen des offenen Prefabs, sonst die der Welt
    pub frame: Frame,
    /// Werkzeuge über dem Bild, zuletzt gezeichnet: Was dahinter liegt, ist nicht unter der Maus
    pub over: Vec<Rect>,
    /// Frage an den Renderer für das nächste Bild
    pub pick: Option<Pick>,
    /// Zuletzt aufgezogener Rahmen, die Antwort darauf kommt erst später
    pub framed: Option<Rect>,
    pub hint: Option<String>,
    /// Die Kamera gleitet dorthin
    pub goal: Option<Cam>,
    /// Statt der eigenen Kamera: Blick durch die einer Zwischenszene
    pub film: Option<crate::sequence::eval::Film>,
    /// Figuren und Dinge stehen für dieses Bild, wo die Zwischenszene sie hat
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
            frame: Default::default(),
            over: vec![],
            pick: Default::default(),
            framed: Default::default(),
            hint: Default::default(),
            goal: Default::default(),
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
        // Man kommt zum Auswählen zurück, nicht mit dem Pinsel in der Hand
        let stays = !matches!(all.tool, Tool::Measure | Tool::Brush | Tool::Block | Tool::Land | Tool::Tiles);
        let tool = if stays { all.tool } else { Tool::default() };
        let (show, space, pivot, craft) = (all.show, all.space, all.pivot, all.craft.clone());
        Self { show, tool, space, pivot, craft, saved: all.clone(), all, ..Default::default() }
    }
    /// Szene gewechselt: ihre letzte Ansicht, sonst die Kamera der Szene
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
    /// Die Szene heißt jetzt anders, ihre Kameras bleiben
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
    /// Kamera, mit der gezeichnet wird
    pub fn view(&self) -> Cam {
        match &self.film {
            Some(f) => f.cam,
            None => self.side.map_or(self.cam, |s| s.of(&self.cam)),
        }
    }
    /// Zurück zur eigenen Kamera. Eine 2D-Szene sieht man auch dann gerade von vorn
    pub fn own_view(&mut self) {
        self.side = self.flat.then_some(Side::Front);
    }
    pub fn framed(&self, p: egui::Pos2) -> bool {
        self.framed.is_none_or(|r| r.contains(p))
    }
    /// Zwischen Bildschirm und den Achsen, in denen gearbeitet wird: denen der Zahlen im Text
    pub fn proj(&self) -> Proj {
        Proj::within(&self.view(), self.rect, &self.frame)
    }
    /// Zwischen Bildschirm und Welt, für die Kamera und alles, was in der Welt steht
    pub fn world(&self) -> Proj {
        Proj::new(&self.view(), self.rect)
    }
    /// Zeile unten im Fenster
    pub fn hint(&self) -> String {
        self.hint.clone().unwrap_or_else(|| {
            let t = if self.flat {
                "Right or middle mouse pan   Wheel zoom   F focus   W move   E rotate   R scale"
            } else if self.flying {
                "WASD fly   Q E down, up   Shift faster   Wheel changes the speed"
            } else {
                "Right mouse fly   Middle mouse pan   Alt + left mouse orbit   Wheel zoom   F focus"
            };
            t.into()
        })
    }
}
