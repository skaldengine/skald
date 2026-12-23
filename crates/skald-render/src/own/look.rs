//! Shader des Spiels an etwas, das kein Material hat: Teilchen und leuchtende Bänder.
use super::{
    Does, Shade, Shelf,
    parse::{PARTICLE, RIBBON},
};
use crate::res::Resources;
use anyhow::{Result, ensure};

/// Ein Shader mit Werten, irgendwo im Bild
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OwnLook {
    pub shader: String,
    pub values: Shade,
}
/// Wofür ein Shader gebraucht wird
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hook {
    Particle,
    Ribbon,
}
impl Hook {
    fn wants(self) -> &'static str {
        match self {
            Self::Particle => PARTICLE,
            Self::Ribbon => RIBBON,
        }
    }
    fn has(self, d: Does) -> bool {
        match self {
            Self::Particle => d.particle,
            Self::Ribbon => d.ribbon,
        }
    }
}
impl Shelf {
    /// Taugt dieser Shader hierfür, und passen die Werte zu ihm? Ohne Namen darf es auch keine Werte geben
    pub fn fits(&self, hook: Hook, shader: &str, values: &Shade) -> Result<()> {
        if shader.is_empty() {
            ensure!(values.is_empty(), "`values` belong to a shader of the game, add `shader = \"name\"`");
            return Ok(());
        }
        let s = self.get(shader)?.1;
        ensure!(hook.has(s.does), "{} needs a function `{}` to be used here", s.label, hook.wants());
        s.check(values)
    }
}
impl Resources {
    /// Zeilen für diese Shader anhängen: erst je einer (Nummer, erste Zeile seiner Werte), dahinter die Werte. Wer
    /// fehlt, hat die Nummer 0, dann gilt das Aussehen der Engine. Rückgabe: die erste Zeile
    pub(super) fn own_looks(&self, hook: Hook, all: &[OwnLook], out: &mut Vec<[f32; 4]>) -> u32 {
        let base = out.len();
        out.resize(base + all.len(), [0.0; 4]);
        for (k, l) in all.iter().enumerate() {
            let Some((nr, _)) = self.own.shelf.find(&l.shader).filter(|s| hook.has(s.1.does)) else { continue };
            let first = self.own_rows(nr, [Some(&l.values), None, None], out) as f32;
            out[base + k] = [nr as f32, first, first, 0.0];
        }
        base as u32
    }
}
