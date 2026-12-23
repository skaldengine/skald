//! Teilchen, wie das Spiel sie bestellt: Arten, Stöße und Uhrzeit. Bewegt werden sie auf der Karte, siehe
//! `frame/effects`. Gegenstück der Speicherlayouts: shaders/effect_types.slang
use bytemuck::{Pod, Zeroable};
use glam::Vec3;

/// Stützstellen der Verläufe über das Leben eines Teilchens
pub const STEPS: usize = 16;

pub const LOOK_SMOKE: u32 = 0;
pub const LOOK_GLOW: u32 = 1;
pub const LOOK_CHUNK: u32 = 2;
pub const LOOK_SPARK: u32 = 3;
pub const LOOK_FLAME: u32 = 4;
pub const LOOK_DROP: u32 = 5;
pub const LOOK_LEAF: u32 = 6;
pub const LOOK_MOTE: u32 = 7;
pub const LOOK_FLASH: u32 = 8;
pub const LOOK_STAR: u32 = 9;
pub const LOOK_SHARD: u32 = 10;
pub const LOOK_PAPER: u32 = 11;
pub const LOOK_BUBBLE: u32 = 12;
/// Diese beiden verbiegen nur, was hinter ihnen liegt
pub const LOOK_HAZE: u32 = 13;
pub const LOOK_SHOCK: u32 = 14;
/// So viele Farben kann eine Art zur Auswahl haben
pub const PALETTE: usize = 6;

/// Trifft auf Festes: gleitet weiter, prallt ab, bleibt liegen, vergeht
pub const HIT_SLIDE: u32 = 1;
pub const HIT_BOUNCE: u32 = 2;
pub const HIT_LAND: u32 = 3;
pub const HIT_DIE: u32 = 4;
/// Schalter in `EffectKind::flags`, darunter liegt `HIT_…`
pub const FX_SINKS: u32 = 8;
pub const FX_FLOATS: u32 = 16;
pub const FX_CHILD_HIT: u32 = 32;
pub const FX_CHILD_END: u32 = 64;
pub const FX_WATER: u32 = 128;

/// Eine Art von Teilchen: Aussehen, Kräfte und Verläufe
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct EffectKind {
    /// Farbe und Deckkraft, je zwei halbe Zahlen in einer
    pub color: [[u32; 2]; STEPS],
    /// Größe im Verhältnis zum Anfang, ebenso gepackt
    pub size: [u32; STEPS / 2],
    pub look: u32,
    pub flags: u32,
    pub gravity: f32,
    pub drag: f32,
    pub wind: f32,
    pub swirl: f32,
    pub swirl_scale: f32,
    pub swirl_speed: f32,
    pub bounce: f32,
    /// Farbe vom Boden, 0 bis 1
    pub ground: f32,
    /// Anteil Licht der Umgebung, 0 = leuchtet nur selbst
    pub lit: f32,
    /// Länge in Flugrichtung, in Sekunden Weg
    pub stretch: f32,
    /// Umdrehungen in rad/s, zufällig in beide Richtungen
    pub spin: f32,
    /// So weich läuft es in Flächen hinein, Meter
    pub soft: f32,
    /// Vorlage in `EffectsView::models`, die beim Aufprall oder am Ende entsteht, und wie viele davon
    pub child: u32,
    pub childs: u32,
    /// Farben, von denen jedes Teilchen eine bekommt, gepackt wie `color`
    pub palette: [[u32; 2]; PALETTE],
    pub palette_n: u32,
    pub pad: u32,
}

fn both(p: u32) -> [f32; 2] {
    [p as u16, (p >> 16) as u16].map(|h| half::f16::from_bits(h).to_f32())
}
impl EffectKind {
    /// Farbe mit Deckkraft und Größe nach dem Anteil `q` des Lebens, wie `color_over` und `size_over` auf der Karte
    pub fn over(&self, q: f32) -> ([f32; 4], f32) {
        let x = q.clamp(0.0, 1.0) * (STEPS - 1) as f32;
        let i = (x as usize).min(STEPS - 2);
        let color = |i: usize| {
            let [[r, g], [b, a]] = self.color[i].map(both);
            [r, g, b, a]
        };
        let size = |i: usize| both(self.size[i / 2])[i % 2];
        let mix = |a: f32, b: f32| a + (b - a) * (x - i as f32);
        let (a, b) = (color(i), color(i + 1));
        (std::array::from_fn(|k| mix(a[k], b[k])), mix(size(i), size(i + 1)))
    }
    /// Eine Farbe aus der Auswahl, `r` von 0 bis 1
    pub fn shade(&self, r: f32) -> [f32; 3] {
        let n = (self.palette_n as usize).min(PALETTE);
        if n == 0 {
            return [1.0; 3];
        }
        let [[r, g], [b, _]] = self.palette[((r * n as f32) as usize).min(n - 1)].map(both);
        [r, g, b]
    }
}

/// Teilchen, die zugleich entstehen. Als Vorlage für Kinder zählt nur, was nicht den Ort betrifft
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct EffectBatch {
    pub pos: [f32; 3],
    pub count: u32,
    /// Weg der Quelle in der Zeit `span`
    pub step: [f32; 3],
    pub kind: u32,
    /// Halbe Kanten des Ortes, `shape`: 0 Kasten, 1 Kugel, 2 Ring
    pub area: [f32; 3],
    pub shape: u32,
    pub vel: [f32; 3],
    pub spread: f32,
    pub rot: [f32; 4],
    pub tint: [f32; 4],
    pub life: [f32; 2],
    pub size: [f32; 2],
    /// Sekunden seit der Entstehung und über welche Zeit davor sie sich verteilt
    pub age: f32,
    pub span: f32,
    /// Tempo von der Mitte weg
    pub outward: f32,
    pub seed: u32,
    /// Vom Renderer gesetzt: Nummer des ersten Teilchens
    pub first: u32,
    pub pad: [u32; 3],
}

/// Was der Renderer über die Teilchen eines Bildes wissen muss
#[derive(Clone, Debug, Default)]
pub struct EffectsView {
    /// Andere Zahl = andere Welt: Alles Alte vergeht
    pub world: u64,
    /// Uhr der Teilchen. Bleibt sie stehen, stehen auch sie
    pub now: f64,
    /// Danach lebt sicher keines mehr
    pub until: f64,
    /// Nummer des letzten Stoßes. Sie steigt mit jedem
    pub nr: u64,
    pub wind: Vec3,
    pub kinds: Vec<EffectKind>,
    pub models: Vec<EffectBatch>,
    /// Neu seit dem letzten Bild
    pub batches: Vec<EffectBatch>,
}
