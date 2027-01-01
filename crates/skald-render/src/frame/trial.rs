pub const T_LEAVES: u64 = 1;
pub const T_WIND: u64 = 2;
pub const T_FOAM: u64 = 4;
pub const T_SPREAD: u64 = 8;
pub const T_JUMP: u64 = 16;
pub const T_LIFT: u64 = 32;
pub const T_SHINE: u64 = 64;
pub const T_FRESH: u64 = 128;
pub const T_FAR: u64 = 1 << 15;

impl crate::Renderer {
    pub(super) fn off(&self) -> u64 {
        let full = self.quality.samples > 1 || self.quality.reference || self.reference == 2;
        self.tests | if full { all_savings() } else { 0 }
    }
    pub(super) fn start_afresh(&mut self) {
        if self.tests & T_FRESH != 0 {
            self.fields.forget();
            self.passes.rays.iter_mut().for_each(|r| r.world.forget());
        }
    }
}

pub struct Saving {
    pub name: &'static str,
    pub text: &'static str,
    pub bit: u64,
}
const fn saving(bit: u32, name: &'static str, text: &'static str) -> Saving {
    Saving { name, text, bit: 1 << bit }
}
pub const DENOISE_GROUP: u64 = 1 << 10;
pub const WATER_UNSEEN: u64 = 1 << 17;
pub const CLOUDS_NONE: u64 = 1 << 18;
pub const TRACKS_MARKS: u64 = 1 << 32;
pub const GEOMETRY_ORDER: u64 = 1 << 37;
pub const MATERIALS_OWN: u64 = 1 << 38;
pub const LIGHT_LEAVES: u64 = 1 << 39;
pub const GLASS_PLAIN: u64 = 1 << 42;
pub const SAVINGS: [Saving; 34] = [
    saving(
        DENOISE_GROUP.trailing_zeros(),
        "denoise_group",
        "a tile of 8 x 8 pixels reads its surroundings once and shares them",
    ),
    saving(11, "denoise_past", "the past of a pixel comes from one filtered look where all four neighbours fit"),
    saving(12, "denoise_sun", "how much sunlight varies nearby comes from four filtered looks instead of nine"),
    saving(13, "upscale_group", "a tile of 8 x 8 pixels reads the small picture once and shares it"),
    saving(8, "light_dark", "no ray looks for the sun at night or under a closed cover of clouds"),
    saving(
        LIGHT_LEAVES.trailing_zeros(),
        "light_leaves",
        "a leaf that is tiny in the picture stops rays with its whole card, and nothing reads its texture",
    ),
    saving(14, "fog_rest", "every second cell of the fog rests from its rays for a frame where its past is good"),
    saving(16, "cloud_near", "no look for clouds in front of what is nearer than any cloud can be"),
    saving(
        CLOUDS_NONE.trailing_zeros(),
        "clouds_none",
        "no clouds, no shadow of them and no fog bank are computed while the weather has none",
    ),
    saving(19, "composite_lamps", "a look checks the ball around a glowing lamp before its shape"),
    saving(
        WATER_UNSEEN.trailing_zeros(),
        "water_unseen",
        "no waves and no surface while no water lies in the view, and only the seen stretches of a river",
    ),
    saving(
        TRACKS_MARKS.trailing_zeros(),
        "tracks_marks",
        "the map of tracks is worked on only where a mark falls or snow fills one",
    ),
    saving(
        33,
        "materials_hidden",
        "a layer of moss, snow, soil or rock is not read where it lies wholly under another",
    ),
    saving(34, "materials_side", "a surface without uv reads its second side only where that can show"),
    saving(35, "materials_dry", "no noise for snow, wet edges and rain where none of them can reach"),
    saving(
        MATERIALS_OWN.trailing_zeros(),
        "materials_own",
        "a shader of the game runs only where its material is, not on the whole thing",
    ),
    saving(
        40,
        "materials_slim",
        "the large step only where layers have not ended, and for a shader of the game also paint, a decal or the ground",
    ),
    saving(36, "geometry_leaf", "the edge of a leaf is cut without looking up its thing, cluster and material"),
    saving(
        GEOMETRY_ORDER.trailing_zeros(),
        "geometry_order",
        "leaves are drawn from near to far, so hidden ones are not cut out",
    ),
    saving(
        44,
        "geometry_hidden",
        "the test for hidden clusters reads the depth one or two levels finer with as many looks",
    ),
    saving(20, "glass_half", "every second pixel of glass asks its neighbours where they agree"),
    saving(43, "glass_few", "glass_half waits until glass covers 2048 tiles of 8 x 8 pixels, below that it costs time"),
    saving(21, "glass_pack", "pixels with glass move together before the card works on them"),
    saving(22, "glass_grid", "no ray searches for glass where the processor knows there is none"),
    saving(23, "glass_first", "the first surface is found again on a short stretch"),
    saving(24, "glass_screen", "a look that has left the last body ends in the depth image instead of a ray"),
    saving(25, "glass_rough", "blurred looks end in the blurred picture without any ray"),
    saving(26, "glass_weight", "a look ends where hardly any light is left, and cracks get coarser there"),
    saving(27, "glass_detail", "scratches, fingerprints and decals only on the frontmost surface"),
    saving(28, "glass_colours", "dispersion splits the colours at the exit instead of three looks"),
    saving(29, "glass_rest", "calm light in murky glass is asked every fourth frame, not every second"),
    saving(30, "glass_mirror", "weak mirror images leave out glass between the surface and what is close"),
    saving(41, "glass_unseen", "a veil that is clear at a pixel is passed over by the search and never drawn there"),
    saving(
        GLASS_PLAIN.trailing_zeros(),
        "glass_plain",
        "where nothing but thin panes lies, two small programs draw them, one for the way through and one for mirrors",
    ),
];
pub fn all_savings() -> u64 {
    savings_of("")
}
pub fn savings_of(start: &str) -> u64 {
    SAVINGS.iter().filter(|s| s.name.starts_with(start)).fold(0, |all, s| all | s.bit)
}
impl crate::gpu_types::FrameGpu {
    pub(super) fn off(&self) -> u64 {
        u64::from(self.tests_b) << 32 | u64::from(self.tests)
    }
}
impl super::Ctx<'_> {
    pub(super) fn saves(&self, what: u64) -> bool {
        self.tests & what == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn savings_match_the_shader() {
        let text = include_str!("../../../../shaders/scene_savings.slang");
        for s in &SAVINGS {
            let (name, bit) = (s.name.to_uppercase(), s.bit.trailing_zeros());
            let line = match bit.checked_sub(32) {
                Some(b) => format!("uint2 T_{name} = uint2(0, 1u << {b});"),
                None => format!("uint T_{name} = 1u << {bit};"),
            };
            assert!(text.contains(&line), "{line}");
        }
        assert_eq!(all_savings().count_ones() as usize, SAVINGS.len());
        assert_eq!(savings_of("glass").count_ones(), 14);
        let causes = T_LEAVES | T_WIND | T_FOAM | T_SPREAD | T_JUMP | T_LIFT | T_SHINE | T_FRESH | T_FAR;
        assert_eq!(all_savings() & causes, 0);
    }
}
