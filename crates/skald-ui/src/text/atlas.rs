//! Der Schriftbogen: Abstandsfelder aller Buchstaben, die gerade gebraucht werden, dicht gepackt.
use super::{Kit, outline::Field, svg};
use rayon::prelude::*;
use skald_render::Sheet;
use skald_work::gather;
use std::{collections::HashMap, sync::Arc};

pub const SIZE: [u32; 2] = [4096, 2048];
/// `face` der Zeichen aus `ui.toml`
pub const ICONS: u16 = u16::MAX - 1;
/// Kante eines Zeichens auf dem Bogen, sein Rand
pub const ICON_PX: f32 = 128.0;
const ICON_REACH: f32 = 11.0;

/// Schrift und Nummer eines Buchstabens darin
pub type Key = (u16, u32);
/// Fertig gezeichnet, aber noch nicht auf dem Bogen. `None`: Die Schrift hat dafür nichts
pub type Drawn = Vec<(Key, Option<Field>)>;

/// Ort auf dem Bogen und Kasten in Versalhöhen (Zeichen: in Kanten), y nach unten ab der Grundlinie
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub uv: [f32; 4],
    pub rect: [f32; 4],
}
pub struct Atlas {
    pub sheet: Arc<Sheet>,
    cells: HashMap<Key, Option<Cell>>,
    /// Angefangene Reihe: x, y, Höhe
    row: [u32; 3],
}
impl Default for Atlas {
    fn default() -> Self {
        // Ohne eigene Schrift und Zeichen kostet der Bogen nichts
        Self { sheet: Arc::new(Sheet::empty([4, 4], 1)), cells: HashMap::new(), row: [0; 3] }
    }
}
impl Atlas {
    pub fn get(&self, key: Key) -> Option<Cell> {
        self.cells.get(&key).copied().flatten()
    }
    /// Fehlende Buchstaben gleichzeitig zeichnen und auf den Bogen setzen
    pub fn need(&mut self, kit: &Kit, keys: impl Iterator<Item = Key> + Clone) {
        let todo = self.missing(keys.clone());
        if todo.is_empty() {
            return;
        }
        // Nicht mit rayon: Dort stünde das Bild hinter den Texturen an, die nebenher entpackt werden
        let made = gather(todo.len(), 1, |some, out| out.extend(todo[some].iter().map(|k| (*k, kit.field(*k)))));
        if !self.set(kit, made) {
            // Voll: neu anfangen mit dem, was jetzt gebraucht wird
            self.cells.clear();
            self.row = [0; 3];
            log::info!("The glyph sheet is full and starts again");
            self.need(kit, keys);
        }
    }
    /// Welche davon noch nicht auf dem Bogen sind, jeder einmal
    pub fn missing(&self, keys: impl Iterator<Item = Key>) -> Vec<Key> {
        let mut todo: Vec<_> = keys.filter(|k| !self.cells.contains_key(k)).collect();
        todo.sort_unstable();
        todo.dedup();
        todo
    }
    /// Auf den Bogen setzen, was dort noch fehlt. Falsch: Er ist voll, und der Rest passte nicht mehr
    pub fn set(&mut self, kit: &Kit, mut made: Drawn) -> bool {
        made.retain(|(k, _)| !self.cells.contains_key(k));
        if made.is_empty() {
            return true;
        }
        if self.sheet.size != SIZE {
            self.sheet = Arc::new(Sheet::empty(SIZE, 1));
        }
        // Hohe zuerst, dann bleiben in den Reihen kaum Lücken
        made.sort_by_key(|(k, f)| (f.as_ref().map_or(0, |f| u32::MAX - f.h), *k));
        let fresh = self.row == [0; 3];
        for (k, f) in &made {
            if let Some(f) = f
                && !self.fits(f)
            {
                if fresh {
                    // Selbst ein leerer Bogen reicht nicht: Das bleibt leer, sonst finge er endlos neu an
                    self.cells.insert(*k, None);
                    continue;
                }
                return false;
            }
            let c = f.as_ref().map(|f| self.place(f, kit.unit(k.0)));
            self.cells.insert(*k, c);
        }
        true
    }
    fn fits(&self, f: &Field) -> bool {
        let [x, y, h] = self.row;
        let y = if x + f.w > SIZE[0] { y + h } else { y };
        f.w <= SIZE[0] && y + f.h <= SIZE[1]
    }
    /// Ist noch ein Viertel frei?
    pub fn has_room(&self) -> bool {
        self.row[1] < SIZE[1] / 4 * 3
    }
    fn place(&mut self, f: &Field, unit: f32) -> Cell {
        let [x, y, h] = &mut self.row;
        if *x + f.w > SIZE[0] {
            (*x, *y, *h) = (0, *y + *h, 0);
        }
        let at = [*x, *y];
        self.sheet.put([at[0], at[1], f.w, f.h], &f.px);
        (*x, *h) = (*x + f.w + 1, (*h).max(f.h + 1));
        // Ein halber Punkt Rand bleibt weg, damit nichts vom Nachbarn hineinläuft
        let (w, h) = (SIZE[0] as f32, SIZE[1] as f32);
        let p = |k: u32| at[k as usize] as f32 + 0.5;
        Cell {
            uv: [p(0) / w, p(1) / h, (p(0) + f.w as f32 - 1.0) / w, (p(1) + f.h as f32 - 1.0) / h],
            rect: [(f.x + 0.5) * unit, (0.5 - f.y) * unit, (f.w - 1) as f32 * unit, (f.h - 1) as f32 * unit],
        }
    }
}
impl Kit {
    /// Buchstaben zeichnen, ohne den Bogen festzuhalten. Neben dem Spiel, deshalb auf den Threads fürs Laden
    pub(super) fn draw_ahead(&self, keys: &[Key]) -> Drawn {
        keys.par_iter().map(|k| (*k, self.field(*k))).collect()
    }
    fn field(&self, (face, id): Key) -> Option<Field> {
        if face != ICONS {
            return self.faces.get(face as usize)?.field(id);
        }
        let (d, size) = self.desc.icon.values().nth(id as usize)?.path();
        svg::outline(d, size, ICON_PX).ok()?.field(ICON_REACH)
    }
    fn unit(&self, face: u16) -> f32 {
        self.faces.get(face as usize).map_or(1.0 / ICON_PX, |f| f.unit())
    }
}
