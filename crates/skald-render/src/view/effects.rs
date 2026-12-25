use crate::{FlowView, OwnLook};
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};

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
pub const LOOK_ARC: u32 = 16;
pub const LOOK_RUNE: u32 = 17;
pub const LOOK_CRACK: u32 = 18;
pub const LOOK_STAIN: u32 = 19;
pub const LOOK_VORTEX: u32 = 20;
pub const LOOK_ZAP: u32 = 21;
pub const LOOK_HAZE: u32 = 22;
pub const LOOK_SHOCK: u32 = 23;
pub const PALETTE: usize = 6;

pub const HIT_SLIDE: u32 = 1;
pub const HIT_BOUNCE: u32 = 2;
pub const HIT_LAND: u32 = 3;
pub const HIT_DIE: u32 = 4;
pub const FX_SINKS: u32 = 8;
pub const FX_FLOATS: u32 = 16;
pub const FX_CHILD_HIT: u32 = 32;
pub const FX_CHILD_END: u32 = 64;
pub const FX_WATER: u32 = 128;
pub const FX_SINK: u32 = 256;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub struct EffectKind {
    pub color: [[u32; 2]; STEPS],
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
    pub ground: f32,
    pub lit: f32,
    pub stretch: f32,
    pub spin: f32,
    pub soft: f32,
    pub child: u32,
    pub childs: u32,
    pub palette: [[u32; 2]; PALETTE],
    pub palette_n: u32,
    pub follow: f32,
    pub pull: f32,
    pub orbit: f32,
    pub pull_at: [f32; 3],
    pub pull_range: f32,
    pub trail: f32,
    pub trail_width: f32,
    pub own: u32,
    pub sweep: f32,
}

fn both(p: u32) -> [f32; 2] {
    [p as u16, (p >> 16) as u16].map(|h| half::f16::from_bits(h).to_f32())
}
impl EffectKind {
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
    pub fn shade(&self, r: f32) -> [f32; 3] {
        let n = (self.palette_n as usize).min(PALETTE);
        if n == 0 {
            return [1.0; 3];
        }
        let [[r, g], [b, _]] = self.palette[((r * n as f32) as usize).min(n - 1)].map(both);
        [r, g, b]
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct EffectBatch {
    pub pos: [f32; 3],
    pub count: u32,
    pub step: [f32; 3],
    pub kind: u32,
    pub area: [f32; 3],
    pub shape: u32,
    pub vel: [f32; 3],
    pub spread: f32,
    pub rot: [f32; 4],
    pub tint: [f32; 4],
    pub life: [f32; 2],
    pub size: [f32; 2],
    pub age: f32,
    pub span: f32,
    pub outward: f32,
    pub seed: u32,
    pub first: u32,
    pub home: u32,
    pub thing: u32,
    pub tris: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectHome {
    pub nr: u64,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct EffectGust {
    pub pos: [f32; 3],
    pub radius: f32,
    pub power: f32,
    pub front: f32,
    pub age: f32,
    pub pad: u32,
}
impl EffectGust {
    pub fn at(&self, p: Vec3) -> Vec3 {
        let d = p - Vec3::from(self.pos);
        let l = d.length();
        if l > self.front || self.front <= 0.0 {
            return Vec3::ZERO;
        }
        d * (self.power * (1.0 - l / self.radius) * (0.35 + 0.65 * l / self.front) / l.max(0.1))
    }
}

#[derive(Clone, Debug, Default)]
pub struct EffectsView {
    pub world: u64,
    pub now: f64,
    pub until: f64,
    pub nr: u64,
    pub wind: Vec3,
    pub kinds: Vec<EffectKind>,
    pub looks: Vec<OwnLook>,
    pub models: Vec<EffectBatch>,
    pub batches: Vec<EffectBatch>,
    pub homes: Vec<EffectHome>,
    pub gusts: Vec<EffectGust>,
    pub flows: Vec<FlowView>,
}
