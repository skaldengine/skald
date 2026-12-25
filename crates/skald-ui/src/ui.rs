//! Schrift und Flächen für Spieloberfläche und Dev-Anzeige. Einheiten: Pixel bei 1080 Zeilen, danach skaliert.
use crate::text::{Frames, Kit};
use bytemuck::Zeroable;
use serde::Deserialize;
use skald_render::{OwnLook, Shade, Sheet, UiItem};
use std::{collections::HashMap, sync::Arc};

#[derive(Deserialize, Clone)]
struct Glyph {
    uv: [f32; 4],
    w: f32,
    adv: f32,
}
#[derive(Deserialize, Clone)]
pub struct Font {
    x0: f32,
    y0: f32,
    h: f32,
    /// Breite des Leerzeichens
    #[serde(default = "space")]
    space: f32,
    glyphs: HashMap<char, Glyph>,
}
fn space() -> f32 {
    0.34
}
/// Hat die Schrift keine Kleinbuchstaben, erscheinen sie als Kapitälchen in dieser Größe.
const SMALL: f32 = 0.78;

impl Font {
    pub fn parse(json: &str) -> anyhow::Result<Self> {
        Ok(serde_json::from_str(json)?)
    }
    fn glyph(&self, c: char) -> Option<(&Glyph, f32)> {
        if let Some(g) = self.glyphs.get(&c) {
            return Some((g, if c == 'ß' && !self.glyphs.contains_key(&'s') { SMALL } else { 1.0 }));
        }
        let u = c.to_uppercase().next()?;
        self.glyphs.get(&u).map(|g| (g, SMALL))
    }
    /// Vorschub eines Zeichens
    pub fn advance(&self, c: char, size: f32) -> f32 {
        self.width(c.encode_utf8(&mut [0; 4]), size, 0.0)
    }
    /// Breite bei Schriftgröße `size` (Höhe der Großbuchstaben)
    pub fn width(&self, t: &str, size: f32, spacing: f32) -> f32 {
        let one = |c| match c {
            ' ' => self.space * size,
            c => self.glyph(c).map_or(0.4 * size, |(g, s)| g.adv * s * size),
        };
        t.chars().map(|c| one(c) + spacing).sum::<f32>() - if t.is_empty() { 0.0 } else { spacing }
    }
    pub fn wrap(&self, t: &str, size: f32, max: f32) -> Vec<String> {
        let mut out = vec![];
        for para in t.split('\n') {
            let mut line = String::new();
            for w in para.split(' ') {
                let next = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
                if !line.is_empty() && self.width(&next, size, 0.0) > max {
                    out.push(std::mem::replace(&mut line, w.to_string()));
                } else {
                    line = next;
                }
            }
            out.push(line);
        }
        out
    }
}

#[derive(Clone, Copy)]
pub struct Text {
    pub size: f32,
    pub color: [f32; 4],
    /// 0 links, 0.5 Mitte, 1 rechts
    pub align: f32,
    pub spacing: f32,
    pub shadow: f32,
    /// Dicker machen: 0.1 rettet dünne Striche kleiner Schrift
    pub weight: f32,
}
impl Default for Text {
    fn default() -> Self {
        Self { size: 22.0, color: [1.0; 4], align: 0.0, spacing: 0.0, shadow: 0.6, weight: 0.0 }
    }
}

pub struct Ui {
    pub font: Font,
    pub items: Vec<UiItem>,
    /// Shader des Spiels, auf die Stücke davon zeigen
    pub looks: Vec<OwnLook>,
    /// Breite bei 1080 Zeilen
    pub width: f32,
    pub k: f32,
    /// Schriften, Stile und Bilder des Spiels
    pub kit: Arc<Kit>,
    pub(crate) sheets: Vec<Arc<Sheet>>,
    pub(crate) frames: Frames,
}
impl Ui {
    pub fn new(kit: Arc<Kit>) -> Self {
        let font = kit.built_in().clone();
        let (sheets, frames) = Default::default();
        Self { font, items: vec![], looks: vec![], width: 1920.0, k: 1.0, kit, sheets, frames }
    }
    /// Bogen, auf den [`UiItem::sheet`] zeigt
    pub fn sheet_of(&self, i: &UiItem) -> Option<&Arc<Sheet>> {
        self.sheets.get((i.sheet as usize).checked_sub(1)?)
    }
    /// Größe des Bildschirms in Punkten
    pub fn size(&self) -> [u32; 2] {
        [self.width * self.k, 1080.0 * self.k].map(|v| v.round() as u32)
    }
    pub fn begin(&mut self, out: [u32; 2]) {
        self.items.clear();
        self.looks.clear();
        self.k = out[1] as f32 / 1080.0;
        self.width = out[0] as f32 / self.k;
        self.sheets.clear();
        self.sheets.extend(self.kit.pictures.values().cloned());
        self.frames.begin(self.k);
    }
    pub(crate) fn item(&mut self, r: [f32; 4], color: [f32; 4], kind: u32) -> &mut UiItem {
        let (k, frame) = (self.k, self.frames.now());
        self.items.push(UiItem {
            rect: r.map(|v| v * k),
            uv: [0.0; 4],
            color,
            color2: color,
            radius: 0.0,
            soft: 0.0,
            kind,
            param: 0.0,
            frame,
            ..Zeroable::zeroed()
        });
        self.items.last_mut().unwrap()
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4], radius: f32, soft: f32) {
        let k = self.k;
        let i = self.item([x, y, w, h], color, 0);
        (i.radius, i.soft) = (radius * k, soft * k);
    }
    pub fn gradient(&mut self, x: f32, y: f32, w: f32, h: f32, a: [f32; 4], b: [f32; 4], down: bool) {
        self.item([x, y, w, h], a, if down { 2 } else { 0 }).color2 = b;
    }
    /// Ein Rechteck, das ein Shader des Spiels zeichnet, auf Wunsch mit einem Bild
    pub fn shader(&mut self, r: [f32; 4], shader: &str, values: Shade, color: [f32; 4], picture: Option<&Arc<Sheet>>) {
        let (k, own) = (self.k, self.looks.len() as u32);
        self.looks.push(OwnLook { shader: shader.into(), values });
        let sheet = picture.map_or(0, |p| self.sheet(p));
        let i = self.item(r, color, 8);
        (i.edge, i.own, i.sheet) = (k, own, sheet);
    }
    /// Ring mit Füllstand 0..1
    pub fn ring(&mut self, x: f32, y: f32, r: f32, thick: f32, fill: f32, color: [f32; 4]) {
        let k = self.k;
        let i = self.item([x - r, y - r, r * 2.0, r * 2.0], color, 3);
        (i.radius, i.param) = ((r - thick) * k, fill);
    }
    /// Strich mit runden Enden
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], thick: f32, color: [f32; 4]) {
        self.stroke(a, b, thick, color, color, 0.0);
    }
    /// Rahmen, `thick` nach innen
    pub fn frame(&mut self, rect: [f32; 4], thick: f32, color: [f32; 4], radius: f32) {
        let k = self.k;
        let i = self.item(rect, [color[0], color[1], color[2], 0.0], 7);
        (i.radius, i.edge, i.color2) = (radius * k, thick * k, color);
    }
    /// `y` ist die Grundlinie. Gibt die Breite zurück.
    pub fn text(&mut self, x: f32, y: f32, t: &str, s: Text) -> f32 {
        if self.kit.has_fonts() { self.kit_text(x, y, t, s) } else { self.old_text(x, y, t, s) }
    }
    /// Mit der eingebauten Schrift
    pub(crate) fn old_text(&mut self, x: f32, y: f32, t: &str, s: Text) -> f32 {
        let w = self.font.width(t, s.size, s.spacing);
        let mut at = x - w * s.align;
        for c in t.chars() {
            if c == ' ' {
                at += self.font.space * s.size + s.spacing;
                continue;
            }
            let Some((g, k)) = self.font.glyph(c) else {
                at += 0.4 * s.size + s.spacing;
                continue;
            };
            let z = s.size * k;
            let (r, uv, adv) =
                ([at + self.font.x0 * z, y - self.font.y0 * z, g.w * z, self.font.h * z], g.uv, g.adv * z);
            let i = self.item(r, s.color, 1);
            (i.uv, i.soft, i.param) = (uv, s.shadow, s.weight);
            at += adv + s.spacing;
        }
        w
    }
}
