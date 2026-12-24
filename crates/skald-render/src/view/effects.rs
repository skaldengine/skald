//! Teilchen, wie das Spiel sie bestellt: Arten, Stöße und Uhrzeit. Bewegt werden sie auf der Karte, siehe
//! `frame/effects`. Gegenstück der Speicherlayouts: shaders/effect_types.slang
use crate::{FlowView, OwnLook};
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};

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
pub const LOOK_RING: u32 = 13;
pub const LOOK_SHELL: u32 = 14;
pub const LOOK_COIN: u32 = 15;
/// Ab hier fehlt es in 2D-Szenen: Es liegt in einer Ebene im Raum oder haftet am Boden
pub const LOOK_ARC: u32 = 16;
pub const LOOK_RUNE: u32 = 17;
pub const LOOK_CRACK: u32 = 18;
pub const LOOK_STAIN: u32 = 19;
pub const LOOK_VORTEX: u32 = 20;
pub const LOOK_ZAP: u32 = 21;
/// Diese beiden verbiegen nur, was hinter ihnen liegt
pub const LOOK_HAZE: u32 = 22;
pub const LOOK_SHOCK: u32 = 23;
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
/// Vergeht dort, wohin es gezogen wird
pub const FX_SINK: u32 = 256;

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
    /// Anteil der Bewegung seiner Quelle, den ein Teilchen mitmacht
    pub follow: f32,
    /// Beschleunigung zu einem Punkt der Quelle hin und um ihre y-Achse herum, m/s²
    pub pull: f32,
    pub orbit: f32,
    pub pull_at: [f32; 3],
    /// So weit reicht beides, 0 = überall
    pub pull_range: f32,
    /// Sekunden, die eine Spur zurückreicht, und ihre Breite mal der Größe
    pub trail: f32,
    pub trail_width: f32,
    /// Platz in [`EffectsView::looks`] ab 1, 0 = keiner
    pub own: u32,
    /// So weit reicht der Bogen eines Hiebs, in rad, negativ von links nach rechts
    pub sweep: f32,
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
    /// Halbe Kanten des Ortes, `shape`: 0 Kasten, 1 Kugel, 2 Ring, 3 Oberfläche eines Dings, 4 nur, was davon
    /// höchstens `area[0]` von `pos` weg ist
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
    /// Platz der Quelle in `EffectsView::homes`, 0 = keiner
    pub home: u32,
    /// Bei `shape` 3 und 4 das Ding, auf dem sie entstehen: im Spiel seine Kennung, für die Karte seine Zeile + 1
    pub thing: u32,
    /// Vom Renderer gesetzt: Dreiecke einer Figur
    pub tris: u32,
}
/// Eine Quelle, nach der sich lebende Teilchen richten
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectHome {
    /// Wem der Platz gerade gehört. Wechselt das, springt er
    pub nr: u64,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: f32,
}
/// Druckwelle, die leichte Teilchen vor sich herschiebt
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct EffectGust {
    pub pos: [f32; 3],
    pub radius: f32,
    /// m/s, und wie weit sie schon gekommen ist
    pub power: f32,
    pub front: f32,
    /// Was jünger ist, entstand mit ihr und bleibt unberührt
    pub age: f32,
    pub pad: u32,
}
impl EffectGust {
    /// So schnell ist die Luft bei `p`, wie `blown` in shaders/effect_force.slang
    pub fn at(&self, p: Vec3) -> Vec3 {
        let d = p - Vec3::from(self.pos);
        let l = d.length();
        if l > self.front || self.front <= 0.0 {
            return Vec3::ZERO;
        }
        d * (self.power * (1.0 - l / self.radius) * (0.35 + 0.65 * l / self.front) / l.max(0.1))
    }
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
    /// Shader des Spiels, auf die Arten zeigen
    pub looks: Vec<OwnLook>,
    pub models: Vec<EffectBatch>,
    /// Neu seit dem letzten Bild
    pub batches: Vec<EffectBatch>,
    /// Der erste Platz ist leer. Ohne solche Quellen fehlt auch er
    pub homes: Vec<EffectHome>,
    pub gusts: Vec<EffectGust>,
    /// Strömende Feuer und Rauch, die nächsten zuerst
    pub flows: Vec<FlowView>,
}
