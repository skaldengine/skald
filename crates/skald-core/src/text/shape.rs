//! Aus Zeichen werden Buchstaben: Richtung, Schriftsystem und Schriftdatei je Stück bestimmen, dann formt HarfRust.
use super::face::Slot;
use harfrust::{Buffer, Direction, Feature, Language, Script, ShapeOptions, ShaperFont, Tag, shape};
use std::{ops::Range, sync::Arc};
use unicode_script::{Script as S, UnicodeScript};

/// Platzhalter im Text für Zeichen und Tasten
pub const OBJECT: char = '\u{fffc}';
/// `face` eines Platzhalters
pub const NO_FACE: u16 = u16::MAX;

/// Ein geformter Buchstabe. Vorschub und Versatz in Bildpunkten
#[derive(Clone, Copy, Debug)]
pub struct Letter {
    pub face: u16,
    pub id: u32,
    pub byte: usize,
    pub adv: f32,
    pub off: [f32; 2],
    pub style: u16,
}
/// Stück mit gleicher Richtung, Schrift und gleichem Stil. Die Buchstaben stehen von links nach rechts
pub struct Run {
    pub range: Range<usize>,
    pub letters: Vec<Letter>,
}
/// Was für ein Zeichen gilt
#[derive(Clone, Copy, PartialEq)]
struct Kind {
    level: u8,
    style: u16,
    face: u16,
    script: S,
}
pub struct Shaper<'a> {
    pub faces: &'a [Arc<Slot>],
    pub lang: Option<Language>,
    /// Zu jedem Stil: Größe, Abstand und die Schriftdateien der Reihe nach
    pub styles: Vec<(f32, f32, &'a [u16])>,
    /// Breiten der Platzhalter in der Reihenfolge des Textes
    pub objects: Vec<f32>,
}
impl Shaper<'_> {
    /// `text` ist der ganze Text, `at` nennt zu jedem Byte Richtung und Stil
    pub fn runs(&self, text: &str, at: impl Fn(usize) -> (u8, u16)) -> Vec<Run> {
        let mut out: Vec<Run> = vec![];
        let mut now: Option<(usize, Kind)> = None;
        for (i, c) in text.char_indices() {
            let (level, style) = at(i);
            let k = self.kind(c, level, style, now.map(|n| n.1));
            match &mut now {
                Some((_, n)) if *n == k && c != OBJECT => {}
                // Anfangs ohne eigenes Schriftsystem (Anführungszeichen, Ziffern): richtet sich nach dem ersten Wort
                Some((_, n)) if plain(n.script) && c != OBJECT && Kind { script: k.script, ..*n } == k => *n = k,
                _ => {
                    if let Some((from, n)) = now.replace((i, k)) {
                        out.push(self.form(text, from..i, n));
                    }
                }
            }
        }
        if let Some((from, k)) = now {
            out.push(self.form(text, from..text.len(), k));
        }
        out
    }
    fn kind(&self, c: char, level: u8, style: u16, before: Option<Kind>) -> Kind {
        if c == OBJECT {
            return Kind { level, style, face: NO_FACE, script: S::Common };
        }
        let before = before.filter(|b| b.style == style && b.face != NO_FACE);
        let mut script = c.script();
        // Satzzeichen, Leerzeichen und Akzente bleiben bei dem, was vor ihnen steht
        let lone = plain(script);
        if lone && let Some(b) = before {
            script = b.script;
        }
        let fonts = self.styles[style as usize].2;
        let has = |f: &u16| self.faces[*f as usize].has(c).is_some();
        let face = before.map(|b| b.face).filter(|f| lone && has(f));
        let face = face.or_else(|| fonts.iter().copied().find(has)).or(fonts.first().copied());
        Kind { level, style, face: face.unwrap_or(NO_FACE), script }
    }
    fn form(&self, text: &str, range: Range<usize>, k: Kind) -> Run {
        let (size, spacing, _) = self.styles[k.style as usize];
        if k.face == NO_FACE {
            let id = text[..range.start].matches(OBJECT).count() as u32;
            let adv = self.objects.get(id as usize).copied().unwrap_or(0.0);
            let l = Letter { face: NO_FACE, id, byte: range.start, adv, off: [0.0; 2], style: k.style };
            return Run { range, letters: vec![l] };
        }
        let f = &self.faces[k.face as usize];
        let mut b = Buffer::new();
        text[range.clone()].char_indices().for_each(|(i, c)| b.push(c as u32, (range.start + i) as u32));
        b.set_direction(if k.level & 1 == 1 { Direction::RightToLeft } else { Direction::LeftToRight });
        let script = if plain(k.script) { S::Latin } else { k.script };
        let tag = script.short_name().as_bytes().try_into().ok().map(Tag::new);
        b.set_script(tag.and_then(Script::from_iso15924_tag));
        b.set_language(self.lang.clone());
        // Gesperrte Schrift hat keine Ligaturen, verbundene Schrift lässt sich nicht sperren
        let joined = matches!(k.script, S::Arabic | S::Syriac | S::Devanagari | S::Bengali | S::Mongolian);
        let spacing = if joined { 0.0 } else { spacing };
        let off = [Feature::new(Tag::new(b"liga"), 0, ..), Feature::new(Tag::new(b"clig"), 0, ..)];
        let o = ShapeOptions::new().features(if spacing != 0.0 { &off } else { &[] });
        if let Err(e) = shape(&ShaperFont::new(&f.font), &mut b, o) {
            log::warn!("text '{}': {e:?}", &text[range.clone()]);
            return Run { range, letters: vec![] };
        }
        let z = size / f.cap / f.font.units_per_em() as f32;
        let one = |(i, p): (&harfrust::GlyphInfo, &harfrust::GlyphPosition)| Letter {
            face: k.face,
            id: i.glyph_id,
            byte: i.cluster as usize,
            adv: p.x_advance as f32 * z + if p.x_advance != 0 { spacing } else { 0.0 },
            off: [p.x_offset as f32 * z, p.y_offset as f32 * z],
            style: k.style,
        };
        Run { range, letters: b.glyph_infos().iter().zip(b.glyph_positions()).map(one).collect() }
    }
}
fn plain(s: S) -> bool {
    matches!(s, S::Common | S::Inherited | S::Unknown)
}
