//! Fertig gesetzter Text: jeder Buchstabe mit seinem Ort, bereit zum Zeichnen in jedem Bild.
use super::{
    Kit, Style, flow,
    flow::Widths,
    markup::{Piece, parse},
    shape::{NO_FACE, OBJECT, Shaper},
};
use std::{hash::Hash, sync::Arc};
use unicode_bidi::{BidiInfo, Level};

/// Wie der Text fließt
#[derive(Clone, Copy, Debug)]
pub struct Flow {
    /// Breite, ab der umbrochen wird
    pub max: f32,
    /// 0 links vom Ankerpunkt an, 0.5 mittig, 1 rechts
    pub align: f32,
    /// Zeilen gleich lang machen statt die ersten voll
    pub even: bool,
    /// Text von rechts nach links tauscht links und rechts
    pub mirror: bool,
}
impl Default for Flow {
    fn default() -> Self {
        Self { max: f32::INFINITY, align: 0.0, even: false, mirror: false }
    }
}
impl Hash for Flow {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        (self.max.to_bits(), self.align.to_bits(), self.even, self.mirror).hash(h);
    }
}
pub struct Glyph {
    pub face: u16,
    pub id: u32,
    /// Ursprung auf der Grundlinie, y nach unten, ab dem Ankerpunkt in der Höhe der ersten Großbuchstaben
    pub x: f32,
    pub y: f32,
    pub style: u16,
    /// Das wievielte Zeichen des Textes
    pub nth: u32,
    pub adv: f32,
    /// In welcher Zeile
    pub row: u16,
}
pub enum Object {
    Icon(String),
    Key(Arc<Layout>),
}
#[derive(Default)]
pub struct Layout {
    pub glyphs: Vec<Glyph>,
    pub styles: Vec<Style>,
    pub objects: Vec<Object>,
    pub w: f32,
    pub h: f32,
    /// Breite jeder Zeile
    pub lines: Vec<f32>,
    /// Zeichen insgesamt
    pub count: u32,
    /// Abstand der Zeilen
    pub step: f32,
    /// Der erste Absatz läuft von rechts nach links
    pub rtl: bool,
}

impl Kit {
    pub(super) fn set(&self, rich: &str, base: &Style, o: Flow) -> Layout {
        let mut l = Layout { styles: vec![base.clone()], ..Default::default() };
        let (text, spans, objects) = self.collect(rich, &mut l);
        let info = BidiInfo::new(&text, self.is_rtl().then(Level::rtl));
        let level = |i: usize| {
            let k = spans.partition_point(|s| s.0 <= i) - 1;
            (info.levels[i].number(), spans[k].1)
        };
        let shaper = Shaper {
            faces: &self.faces,
            lang: self.tongue(),
            styles: l.styles.iter().map(|s| (s.size, s.spacing, self.family(&s.font))).collect(),
            objects,
        };
        let runs = if self.has_fonts() {
            shaper.runs(&text, level)
        } else {
            let styles: Vec<_> = shaper.styles.iter().map(|s| (s.0, s.1)).collect();
            self.plain_runs(&text, level, &styles, &shaper.objects)
        };
        // Wie viele Zeichen vor jedem Byte stehen
        let mut nth = vec![0; text.len() + 1];
        text.char_indices().enumerate().for_each(|(n, (i, _))| nth[i] = n as u32);
        l.count = text.chars().count() as u32;
        l.rtl = info.paragraphs.first().is_some_and(|p| p.level.is_rtl());
        let step = l.styles.iter().map(|s| s.size * s.line).fold(0.0, f32::max);
        l.step = step;
        for par in &info.paragraphs {
            let whole = par.range.start..par.range.start + text[par.range.clone()].trim_end_matches(['\n', '\r']).len();
            let w = Widths::new(&whole, &runs);
            let align = if o.mirror && par.level.is_rtl() { 1.0 - o.align } else { o.align };
            for line in flow::lines(&text, whole.clone(), &w, o.max, o.even) {
                let y = l.lines.len() as f32 * step;
                let wide = w.of(&line) - if line.is_empty() { 0.0 } else { base.spacing };
                let mut x = -wide * align;
                for t in flow::visual(&info, par, line, &runs) {
                    let (gx, gy) = (x + t.off[0], y - t.off[1]);
                    let (nth, row) = (nth[t.byte], l.lines.len() as u16);
                    let g = Glyph { face: t.face, id: t.id, x: gx, y: gy, style: t.style, nth, adv: t.adv, row };
                    l.glyphs.push(g);
                    x += t.adv;
                }
                l.w = l.w.max(wide);
                l.lines.push(wide);
            }
        }
        l.h = (l.lines.len().max(1) - 1) as f32 * step + base.size;
        l
    }
    /// Auszeichnungen auflösen: der reine Text, ab welchem Byte welcher Stil gilt, Breiten der eingesetzten Zeichen
    fn collect(&self, rich: &str, l: &mut Layout) -> (String, Vec<(usize, u16)>, Vec<f32>) {
        let (mut text, mut spans, mut wide) = (String::new(), vec![(0, 0)], vec![]);
        // Das Zeichen für Eingesetztes darf niemand selbst schreiben, auch kein Fremder in seinem Namen
        let own = rich.replace(OBJECT, "\u{fffd}");
        let rich = if self.has_fonts() { apostrophes(&own) } else { own.as_str().into() };
        for p in parse(&rich) {
            let (Piece::Text { styles, .. } | Piece::Icon { styles, .. } | Piece::Key { styles, .. }) = &p;
            let style = self.nested(&l.styles[0].clone(), styles);
            let k = l.styles.iter().position(|s| *s == style).unwrap_or_else(|| {
                l.styles.push(style.clone());
                l.styles.len() - 1
            });
            spans.push((text.len(), k as u16));
            match p {
                Piece::Text { text: t, .. } if style.upper => text += &t.to_uppercase(),
                Piece::Text { text: t, .. } => text += &t,
                Piece::Icon { name, .. } => {
                    text.push(OBJECT);
                    wide.push(style.size * 1.75);
                    l.objects.push(Object::Icon(name));
                }
                Piece::Key { action, .. } => {
                    text.push(OBJECT);
                    let small = Style { size: style.size * 0.82, spacing: 0.0, shadow: 0.0, ..style.clone() };
                    let label = self.layout(&self.key_label(&action), &small, Flow::default());
                    wide.push((label.w + style.size * 1.1).max(style.size * 1.9) + style.size * 0.3);
                    l.objects.push(Object::Key(label));
                }
            }
        }
        (text, spans, wide)
    }
}
/// „don't“ bekommt das Zeichen, das Setzer nehmen
fn apostrophes(t: &str) -> std::borrow::Cow<'_, str> {
    if !t.contains('\'') {
        return t.into();
    }
    let mut last = ' ';
    let one = |c: char| {
        let c = if c == '\'' && last.is_alphabetic() { '\u{2019}' } else { c };
        last = c;
        c
    };
    t.chars().map(one).collect::<String>().into()
}
impl Glyph {
    pub fn is_object(&self) -> bool {
        self.face == NO_FACE
    }
}
