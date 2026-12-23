//! Ohne eigene Schriften: gesetzter Text aus der eingebauten Schrift, damit alles andere davon nichts merkt.
use super::{
    Kit,
    shape::{Letter, NO_FACE, OBJECT, Run},
};

/// `face` der eingebauten Schrift, `id` ist dann das Zeichen selbst
pub const BUILT_IN: u16 = u16::MAX - 2;

impl Kit {
    /// Ein Stück je Wort und Platzhalter. `styles`: Größe und Abstand
    pub(super) fn plain_runs(
        &self,
        text: &str,
        at: impl Fn(usize) -> (u8, u16),
        styles: &[(f32, f32)],
        objects: &[f32],
    ) -> Vec<Run> {
        let mut n = 0;
        let mut out: Vec<Run> = vec![];
        for (byte, c) in text.char_indices() {
            let style = at(byte).1;
            let (size, spacing) = styles[style as usize];
            let l = |face, id, adv| Letter { face, id, byte, adv, off: [0.0; 2], style };
            let l = if c == OBJECT {
                n += 1;
                l(NO_FACE, n - 1, objects.get(n as usize - 1).copied().unwrap_or(0.0))
            } else {
                l(BUILT_IN, c as u32, if c == '\n' { 0.0 } else { self.old.advance(c, size) + spacing })
            };
            out.push(Run { range: byte..byte + c.len_utf8(), letters: vec![l] });
        }
        out
    }
}
