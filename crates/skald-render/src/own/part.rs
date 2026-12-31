use super::{OwnShader, Shelf};

pub(super) const GLASS: &str = "glass.slang";
pub(super) const PANES: [&str; 2] = ["glass_mirrors.slang", "glass_panes.slang"];
pub(super) const VEILS: [&str; 2] = ["find", "shade_glass"];
pub(super) const RAYS: [&str; 10] = [
    "cache_update.slang",
    "rt.slang",
    "rt_clear.slang",
    "rt_many.slang",
    "rt_many_clear.slang",
    "rt_mirror.slang",
    "rt_rays.slang",
    "rt_sparse.slang",
    "rt_sparse_clear.slang",
    "volume_update.slang",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    All,
    Rays,
    Glass,
    Things,
    Land,
    Looks,
}
impl Part {
    pub const EVERY: [Self; 6] = [Self::All, Self::Rays, Self::Glass, Self::Things, Self::Land, Self::Looks];
    pub const fn file(self) -> &'static str {
        match self {
            Self::All => "own_game.slang",
            Self::Rays => "own_game_rays.slang",
            Self::Glass => "own_game_glass.slang",
            Self::Things => "own_game_things.slang",
            Self::Land => "own_game_land.slang",
            Self::Looks => "own_game_looks.slang",
        }
    }
    pub fn has(self, s: &OwnShader) -> bool {
        let d = s.does;
        match self {
            Self::All => true,
            Self::Rays => s.is_seen() || d.decal || d.water,
            Self::Glass => Self::Rays.has(s) || s.is_veil(),
            Self::Things => s.is_solid() || d.decal,
            Self::Land => d.surface && s.on.land || d.decal,
            Self::Looks => {
                s.is_seen() || d.particle || d.ribbon || d.cell || d.speck || d.screen || d.draw || d.light || d.ui
            }
        }
    }
    pub fn dresses(self) -> bool {
        matches!(self, Self::All | Self::Things)
    }
    pub fn shows(self, s: &OwnShader) -> bool {
        self == Self::All || s.is_seen() || self == Self::Glass && s.is_veil()
    }
    pub fn pierces(self, s: &OwnShader) -> bool {
        self.dresses() || self != Self::Land && s.is_seen()
    }
}
impl Shelf {
    pub(super) fn of(&self, part: Part) -> impl Iterator<Item = (usize, &OwnShader)> {
        self.shaders.iter().enumerate().map(|(k, s)| (k + 1, s)).filter(move |s| part.has(s.1))
    }
    pub(super) fn seen(&self) -> usize {
        self.shaders.iter().filter(|s| s.is_seen()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::{super::ShaderFile, *};
    use crate::On;
    fn own(all: &[(&str, &str, On)]) -> skald_gpu::Own {
        let file = |(name, text, on): &(&str, &str, On)| {
            let f =
                ShaderFile { name: name.to_string(), path: name.into(), label: name.to_string(), text: None, on: *on };
            (f, text.to_string())
        };
        Shelf::read(all.iter().map(file).collect()).own().unwrap()
    }
    #[test]
    fn a_plain_veil_is_drawn_but_no_other_ray_knows_it() {
        const SEEN: &str = "void surface(inout Surface s, Point p, Values v) {}";
        const PLAIN: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) {}";
        const VEIL: On = On { veils: true, ..On::NONE };
        const THING: On = On { things: true, ..On::NONE };
        let glow = ("glow", PLAIN, VEIL);
        let o = own(&[glow, ("asphalt", PLAIN, THING)]);
        let of =
            |o: &skald_gpu::Own, part: Part, name: &str| o.made[part.file()].contains(&format!("s_{name}::surface"));
        let traced = |o: &skald_gpu::Own| o.twins.keys().filter(|f| f.contains("glass")).cloned().collect::<Vec<_>>();
        assert_eq!(
            traced(&o),
            ["glass.slang:find", "glass.slang:shade_glass", "glass_mirrors.slang", "glass_panes.slang"]
        );
        assert!(!o.twins.contains_key("rt.slang") && !o.twins.contains_key("water.slang:shade_water"));
        assert!(of(&o, Part::Glass, "glow") && !of(&o, Part::Glass, "asphalt"));
        assert!(!of(&o, Part::Rays, "glow") && !of(&o, Part::Things, "glow") && of(&o, Part::Things, "asphalt"));
        assert!(!own(&[glow]).made.contains_key("own_resolve.slang"), "nothing solid wears a shader");
        let o = own(&[glow, ("frost", SEEN, VEIL)]);
        assert_eq!(traced(&o), ["glass.slang", "glass_mirrors.slang", "glass_panes.slang"]);
        assert!(of(&o, Part::Rays, "frost") && !of(&o, Part::Rays, "glow") && of(&o, Part::Glass, "glow"));
        assert!(o.made["own_rt.slang"].contains(Part::Rays.file()));
    }
}
