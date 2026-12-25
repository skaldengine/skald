use super::effects::{EffectBatch, EffectKind, HIT_DIE, LOOK_SMOKE, PALETTE, STEPS};
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct SparkKind {
    pub color: [[u32; 2]; STEPS],
    pub size: [u32; STEPS / 2],
    pub palette: [[u32; 2]; PALETTE],
    pub palette_n: u32,
    pub look: u32,
    pub hit: u32,
    pub hot: u32,
    pub gravity: f32,
    pub drag: f32,
    pub swirl: f32,
    pub swirl_speed: f32,
    pub stretch: f32,
    pub spin: f32,
    pub bounce: f32,
}
impl SparkKind {
    pub fn new(k: &EffectKind) -> Self {
        Self {
            color: k.color,
            size: k.size,
            palette: k.palette,
            palette_n: k.palette_n.min(PALETTE as u32),
            look: k.look,
            hit: Some(k.flags & 7).filter(|h| *h <= HIT_DIE).unwrap_or(0),
            hot: (k.lit < 0.5 && k.look != LOOK_SMOKE) as u32,
            gravity: k.gravity,
            drag: k.drag,
            swirl: k.swirl,
            swirl_speed: k.swirl_speed,
            stretch: k.stretch,
            spin: k.spin,
            bounce: k.bounce,
        }
    }
    pub fn lands(&self) -> bool {
        self.hit > 0 && self.gravity > 0.0
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct SparkBurst {
    pub rot: [f32; 4],
    pub tint: [f32; 4],
    pub pos: [f32; 3],
    pub first: u32,
    pub step: [f32; 3],
    pub kind: u32,
    pub area: [f32; 3],
    pub shape: u32,
    pub vel: [f32; 3],
    pub spread: f32,
    pub life: [f32; 2],
    pub size: [f32; 2],
    pub age: f32,
    pub span: f32,
    pub outward: f32,
    pub seed: u32,
    pub low: f32,
}
impl SparkBurst {
    pub fn new(b: &EffectBatch, age: f32) -> Self {
        Self {
            rot: b.rot,
            tint: b.tint,
            pos: b.pos,
            first: 0,
            step: b.step,
            kind: 0,
            area: b.area,
            shape: b.shape,
            vel: b.vel,
            spread: b.spread,
            life: b.life,
            size: b.size,
            age,
            span: b.span,
            outward: b.outward,
            seed: b.seed,
            low: -1e9,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct SparkView {
    pub kinds: Vec<SparkKind>,
    pub bursts: Vec<SparkBurst>,
    pub count: u32,
    pub layer: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn as_large_as_in_the_shader() {
        assert_eq!([size_of::<SparkKind>(), size_of::<SparkBurst>()], [252, 132]);
    }
}
