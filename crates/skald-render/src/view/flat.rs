//! Was eine 2D-Szene dem Renderer für ein Bild übergibt. Alle Orte zählen in Metern ab der Bildmitte, x nach rechts,
//! y nach oben: So bleibt es auch weit weg vom Ursprung genau.
use crate::{Art, PoolView, SparkView, WindGpu};
use bytemuck::{Pod, Zeroable};
use std::sync::Arc;

/// Ein Bild: Mitte, halbe Achsen, Ausschnitt und Farbe. Gegenstück: shaders/flat_types.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct SpriteGpu {
    pub pos: [f32; 2],
    /// Halbe Breite und halbe Höhe als Richtungen, darin stecken Drehung und Spiegelung
    pub ax: [f32; 2],
    pub ay: [f32; 2],
    /// Punkte des Bogens an der linken oberen und der rechten unteren Ecke
    pub uv: [f32; 4],
    /// Die Zelle, die nicht verlassen wird, in Punkten
    pub cell: [f32; 4],
    pub tint: [f32; 4],
    /// Stelle in [`FlatView::art`], der Renderer macht daraus die Nummern der Bilder auf der Karte
    pub color: u32,
    pub normal: u32,
    pub glow: u32,
    pub layer: u32,
    pub flags: u32,
    pub glow_power: f32,
    pub lit: f32,
    pub dissolve: f32,
    pub sway: f32,
    pub seed: f32,
    /// Farbe zum Aufblitzen und Umriss, je RGBA in einer Zahl
    pub flash: u32,
    pub outline: u32,
    pub outline_width: f32,
    /// Glanz, 0 = matt
    pub gloss: f32,
}
/// Das Bild wiederholt sich in seiner Zelle
pub const S_REPEAT: u32 = 1;
/// Ohne Bild: eine Fläche in `tint`
pub const S_PLAIN: u32 = 2;
/// Weiche Scheibe statt eines Bildes, für Funken und Staub
pub const S_DOT: u32 = 4;
/// Licht: verdeckt nichts
pub const S_ADD: u32 = 8;
/// Spiegelbild: schwankt wie Wasser
pub const S_MIRROR: u32 = 16;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct LayerGpu {
    pub tint: [f32; 4],
    pub haze: f32,
    /// Unschärfe in Metern
    pub blur: f32,
    /// 1: Ebene des Spiels, was hier leuchtet, beleuchtet auch
    pub ground: f32,
    /// Spiegelbilder schwanken so weit, in Metern
    pub ripple: f32,
}

/// Lampe in der Ebene
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct GlimGpu {
    /// Ort, dazu die Höhe vor der Ebene. Bei der Sonne die Bildmitte in der Welt
    pub pos: [f32; 3],
    pub range: f32,
    pub color: [f32; 3],
    /// Größe der Quelle: weiche Schatten
    pub radius: f32,
    pub dir: [f32; 2],
    /// Kosinus, ab dem der Kegel voll hell ist, und bis zu dem er reicht. -2: kein Kegel
    pub cone: [f32; 2],
    pub flags: u32,
    /// Wie sehr die Luft in seinem Licht leuchtet
    pub air: f32,
}
pub const G_SHADOW: u32 = 1;
/// Alle Strahlen in eine Richtung, von sehr weit weg
pub const G_SUN: u32 = 2;

/// Welche Bilder am Stück auf dieselbe Weise gezeichnet werden
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Brush {
    Plain,
    Multiply,
    /// Eigener Shader des Spiels, Stelle in [`FlatView::effects`]
    Effect(u32),
    /// Wasser und Luft, Stellen in [`FlatView::pools`] und [`FlatView::airs`]
    Pool(u32),
    Air(u32),
    /// Alle Teilchen aus [`FlatView::sparks`]
    Sparks,
}
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub first: u32,
    pub count: u32,
    pub brush: Brush,
}

/// Entwickeln des Bildes, siehe `[canvas.look]`
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct FlatLook {
    pub shadows: [f32; 3],
    pub exposure: f32,
    pub lights: [f32; 3],
    pub contrast: f32,
    pub saturation: f32,
    pub bloom: f32,
    pub bloom_from: f32,
    pub vignette: f32,
    pub grain: f32,
    pub fringe: f32,
    pub heat: f32,
    pub mosaic: f32,
    pub scan: f32,
    pub bend: f32,
    pub flash: [f32; 4],
    /// Um diese Stelle ab der Bildmitte in Metern schließt sich die Blende
    pub iris_at: [f32; 2],
    pub iris: f32,
    /// So viele von `shocks` gelten
    pub shock_count: u32,
    /// Druckwellen: Ort ab der Bildmitte und Halbmesser in Metern, Stärke
    pub shocks: [[f32; 4]; SHOCKS],
}
/// So viele Druckwellen laufen höchstens zugleich
pub const SHOCKS: usize = 4;

#[derive(Clone, Debug)]
pub struct FlatView {
    /// Bilder dieser Szene, die Reihenfolge ist egal
    pub art: Vec<Arc<Art>>,
    /// Von hinten nach vorn
    pub sprites: Vec<SpriteGpu>,
    pub runs: Vec<Run>,
    /// Wem jedes der `sprites` gehört, 0 = der Karte oder niemandem. Nur für Werkzeuge
    pub owner: Vec<u32>,
    pub effects: Vec<String>,
    /// Zahlen für eigene Shader. Welche gilt, steht in den Bits ab 8 von [`SpriteGpu::flags`]
    pub values: Vec<[f32; 4]>,
    pub pools: Vec<PoolView>,
    pub airs: Vec<WindGpu>,
    pub sparks: SparkView,
    pub layers: Vec<LayerGpu>,
    pub glims: Vec<GlimGpu>,
    /// Kanten, die Schatten werfen: je zwei Punkte
    pub walls: Vec<[f32; 4]>,
    /// Feste Flächen als Dreiecke, in die Licht nur ein Stück weit eindringt
    pub solid: Vec<[f32; 2]>,
    pub fit: Fit,
    /// Bildmitte in der Welt, auf der Ebene des Spiels
    pub at: [f32; 2],
    /// So weit steht die Kamera neben dem Punktraster, in Metern
    pub rest: [f32; 2],
    pub back: [[f32; 3]; 4],
    pub ambient: [f32; 3],
    pub haze: [f32; 3],
    /// Anteil der Luft, die im Licht leuchtet
    pub air: f32,
    pub lit: bool,
    pub light_steps: u32,
    pub soak: f32,
    pub bounce: f32,
    pub look: FlatLook,
}

/// Wie viel von der Welt zu sehen ist und in welcher Auflösung
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub pixel: bool,
    /// Punkte je Meter im gezeichneten Bild
    pub texels: f32,
    /// Bildschirmpunkte je gezeichnetem Punkt
    pub scale: f32,
    /// Sichtbare Breite und Höhe in Metern
    pub size: [f32; 2],
}
impl Fit {
    /// `height`: so viele Meter sollen mindestens zu sehen sein, `detail`: Renderauflösung im glatten Stil
    pub fn new(pixel: bool, height: f32, texels: f32, zoom: f32, detail: f32, out: [u32; 2]) -> Self {
        let (w, h) = (out[0].max(1) as f32, out[1].max(1) as f32);
        if pixel {
            // Ganze Zahlen, damit alle Punkte gleich groß sind. Was übrig bleibt, zeigt mehr von der Welt
            let scale = (h / (height * texels) + 1e-3).floor().max(1.0) * zoom;
            return Self { pixel, texels, scale, size: [w / scale / texels, h / scale / texels] };
        }
        let size = [w / h * height / zoom, height / zoom];
        let texels = h / size[1] * detail;
        Self { pixel, texels, scale: 1.0 / detail, size }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pixels_stay_whole() {
        let f = Fit::new(true, 11.25, 16.0, 1.0, 1.0, [2560, 1440]);
        assert_eq!((f.scale, f.size), (8.0, [20.0, 11.25]));
        // Passt nicht genau: lieber mehr zeigen als halbe Punkte
        let f = Fit::new(true, 11.25, 16.0, 1.0, 1.0, [1280, 800]);
        assert_eq!((f.scale, f.size[1]), (4.0, 12.5));
        let f = Fit::new(false, 10.0, 16.0, 2.0, 0.5, [2000, 1000]);
        assert_eq!((f.size, f.texels, f.scale), ([10.0, 5.0], 100.0, 2.0));
    }
}
