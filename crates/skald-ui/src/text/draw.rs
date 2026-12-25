//! Gesetzten Text, Bilder, Zeichen und Formen auf die Oberfläche bringen.
use super::{
    Color, Flow, Kit, Layout, Style,
    atlas::ICONS,
    face::REACH,
    layout::{Glyph, Object},
    plain::BUILT_IN,
};
use crate::ui::{Text, Ui};
use skald_render::{Sheet, UiItem};
use std::sync::Arc;

/// So viele Zeichen lang blendet ein Buchstabe ein, wenn Text nach und nach erscheint
const SOFT: f32 = 5.0;

impl Layout {
    /// Welche Buchstaben der Text vom Bogen braucht
    pub fn letters(&self) -> impl Iterator<Item = (u16, u32)> + Clone {
        self.glyphs.iter().filter(|g| g.face < BUILT_IN).map(|g| (g.face, g.id))
    }
}
impl Ui {
    /// `y`: Oberkante der ersten Großbuchstaben. `shown`: so viele Zeichen sind schon da
    pub fn rich(&mut self, x: f32, y: f32, l: &Layout, alpha: f32, shown: f32) {
        self.rich_rows(x, y, l, alpha, shown, 0..u16::MAX);
    }
    /// Nur einige Zeilen, die erste davon steht bei `y`
    pub fn rich_rows(&mut self, x: f32, y: f32, l: &Layout, alpha: f32, shown: f32, rows: std::ops::Range<u16>) {
        let kit = self.kit.clone();
        let mut atlas = kit.atlas.lock().unwrap();
        atlas.need(&kit, l.letters());
        let sheet = self.sheet(&atlas.sheet);
        let base = y + l.styles[0].size - rows.start as f32 * l.step;
        for g in l.glyphs.iter().filter(|g| rows.contains(&g.row)) {
            let a = alpha * ((shown - g.nth as f32) / SOFT).clamp(0.0, 1.0);
            if a <= 0.0 {
                continue;
            }
            let s = &l.styles[g.style as usize];
            let (gx, gy) = (x + g.x, base + g.y);
            if g.is_object() {
                drop(atlas);
                self.object(l, g, s, [gx, gy], a);
                atlas = kit.atlas.lock().unwrap();
            } else if g.face == BUILT_IN {
                self.built_in(char::from_u32(g.id).unwrap_or(' '), gx, gy, s, a);
            } else if let Some(c) = atlas.get((g.face, g.id)) {
                let r = c.rect.map(|v| v * s.size);
                let i = self.item([gx + r[0], gy + r[1], r[2], r[3]], fade(s.color, a), 4);
                (i.uv, i.sheet, i.soft) = (c.uv, sheet, s.shadow);
                (i.param, i.edge, i.color2) = (s.bold / REACH, s.outline / REACH, s.outline_color);
            }
        }
    }
    fn built_in(&mut self, c: char, x: f32, y: f32, s: &Style, a: f32) {
        let t = Text { size: s.size, color: fade(s.color, a), spacing: 0.0, shadow: s.shadow, ..Default::default() };
        let mut b = [0; 4];
        self.old_text(x, y, c.encode_utf8(&mut b), t);
    }
    /// Zeichen oder Taste mitten im Text, `at` auf der Grundlinie
    fn object(&mut self, l: &Layout, g: &Glyph, s: &Style, at: [f32; 2], a: f32) {
        match &l.objects[g.id as usize] {
            Object::Icon(n) => {
                let z = s.size * 1.55;
                self.icon(n, at[0] + s.size * 0.1, at[1] - s.size * 0.5 - z * 0.5, z, fade(s.color, a), s.shadow);
            }
            Object::Key(label) => {
                let (w, h) = (g.adv - s.size * 0.3, s.size * 1.7);
                let (x, y) = (at[0] + s.size * 0.15, at[1] - s.size * 0.5 - h * 0.5);
                let line = fade(s.color, a * 0.75);
                self.framed([x, y, w, h], fade([0.0, 0.0, 0.0, 0.45], a), s.size * 0.32, s.size * 0.085, line);
                self.rich(x + (w - label.w) * 0.5, at[1] - s.size * 0.5 - label.h * 0.5, label, a, f32::MAX);
            }
        }
    }
    /// Zeichen aus `ui.toml`, `x` und `y` sind links oben. Unbekannte bleiben leer
    pub fn icon(&mut self, name: &str, x: f32, y: f32, size: f32, color: Color, shadow: f32) -> bool {
        let kit = self.kit.clone();
        let Some(id) = kit.icon(name) else { return false };
        let mut atlas = kit.atlas.lock().unwrap();
        atlas.need(&kit, [(ICONS, id)].into_iter());
        let sheet = self.sheet(&atlas.sheet);
        if let Some(c) = atlas.get((ICONS, id)) {
            let r = c.rect.map(|v| v * size);
            let i = self.item([x + r[0], y + size + r[1], r[2], r[3]], color, 4);
            (i.uv, i.sheet, i.soft) = (c.uv, sheet, shadow);
        }
        true
    }
    /// Kasten mit Rand
    pub fn framed(&mut self, r: [f32; 4], fill: Color, radius: f32, edge: f32, line: Color) -> &mut UiItem {
        let k = self.k;
        let i = self.item(r, fill, 7);
        (i.radius, i.edge, i.color2) = (radius * k, edge * k, line);
        i
    }
    /// Strich von a nach b
    pub fn stroke(&mut self, a: [f32; 2], b: [f32; 2], thick: f32, from: Color, to: Color, soft: f32) {
        let (k, h) = (self.k, thick * 0.5);
        let lo = [a[0].min(b[0]) - h, a[1].min(b[1]) - h];
        let hi = [a[0].max(b[0]) + h, a[1].max(b[1]) + h];
        let i = self.item([lo[0], lo[1], hi[0] - lo[0], hi[1] - lo[1]], from, 6);
        i.uv = [a[0] - lo[0], a[1] - lo[1], b[0] - lo[0], b[1] - lo[1]].map(|v| v * k);
        (i.param, i.color2, i.soft) = (h * k, to, soft * k);
    }
    /// Bild in ein Rechteck. `slice`: Rand in Punkten des Bildes, der seine Größe behält (links, oben, rechts, unten)
    pub fn image(&mut self, s: &Arc<Sheet>, r: [f32; 4], uv: [f32; 4], color: Color, radius: f32, slice: [f32; 4]) {
        let (k, sheet) = (self.k, self.sheet(s));
        let mut put = |r: [f32; 4], uv: [f32; 4]| {
            let i = self.item(r, color, 5);
            (i.uv, i.sheet, i.radius) = (uv, sheet, radius * k);
        };
        if slice == [0.0; 4] {
            return put(r, uv);
        }
        let [w, h] = s.size.map(|v| v as f32);
        // Zu kleine Kästen stauchen den Rand
        let t = (r[2] / (slice[0] + slice[2]).max(1e-3)).min(r[3] / (slice[1] + slice[3]).max(1e-3)).min(1.0);
        let m = slice.map(|v| v * t);
        let xs = [r[0], r[0] + m[0], r[0] + r[2] - m[2], r[0] + r[2]];
        let ys = [r[1], r[1] + m[1], r[1] + r[3] - m[3], r[1] + r[3]];
        let (us, vs) = ([0.0, slice[0] / w, 1.0 - slice[2] / w, 1.0], [0.0, slice[1] / h, 1.0 - slice[3] / h, 1.0]);
        for j in 0..3 {
            for i in 0..3 {
                let (rw, rh) = (xs[i + 1] - xs[i], ys[j + 1] - ys[j]);
                if rw > 0.0 && rh > 0.0 {
                    put([xs[i], ys[j], rw, rh], [us[i], vs[j], us[i + 1], vs[j + 1]]);
                }
            }
        }
    }
    /// Nummer eines Bogens in diesem Bild
    pub(crate) fn sheet(&mut self, s: &Arc<Sheet>) -> u32 {
        let k = self.sheets.iter().position(|o| o.id == s.id).unwrap_or_else(|| {
            self.sheets.push(s.clone());
            self.sheets.len() - 1
        });
        k as u32 + 1
    }
    /// `ui:text` mit den Schriften des Spiels. `y` ist die Grundlinie
    pub(crate) fn kit_text(&mut self, x: f32, y: f32, t: &str, s: Text) -> f32 {
        let l = self.kit.simple(t, s);
        self.rich(x, y - s.size, &l, 1.0, f32::MAX);
        l.w
    }
}
impl Kit {
    /// Einzeiliger Text ohne Auszeichnungen
    pub fn simple(&self, t: &str, s: Text) -> Arc<Layout> {
        let style = Style { size: s.size, color: s.color, spacing: s.spacing, shadow: s.shadow, ..Style::default() };
        let flow = Flow { align: s.align, ..Flow::default() };
        if t.contains('<') { self.layout(&t.replace('<', "<<"), &style, flow) } else { self.layout(t, &style, flow) }
    }
}
impl Kit {
    /// Text ohne Auszeichnungen in Zeilen teilen
    pub fn wrap(&self, t: &str, size: f32, max: f32) -> Vec<String> {
        let l = self.simple(t, Text { size, ..Default::default() });
        // Ein Buchstabe kann für mehrere Zeichen stehen, Breiten gehören deshalb zum ersten davon
        let chars: Vec<char> = t.chars().collect();
        let mut wide = vec![0.0; chars.len() + 1];
        l.glyphs.iter().for_each(|g| wide[g.nth as usize] += g.adv);
        let (mut out, mut row, mut word) = (vec![], (String::new(), 0.0), (String::new(), 0.0));
        for (i, c) in chars.iter().chain([&' ']).enumerate() {
            if !c.is_whitespace() {
                word.0.push(*c);
                word.1 += wide[i];
                continue;
            }
            if row.1 + word.1 > max && !row.0.is_empty() {
                out.push(std::mem::take(&mut row).0.trim_end().to_string());
            }
            row.0 += &word.0;
            row.1 += word.1 + wide[i];
            row.0.push(' ');
            word = Default::default();
            if *c == '\n' {
                out.push(std::mem::take(&mut row).0.trim_end().to_string());
            }
        }
        out.push(row.0.trim_end().to_string());
        out
    }
}
fn fade(c: Color, a: f32) -> Color {
    [c[0], c[1], c[2], c[3] * a]
}
