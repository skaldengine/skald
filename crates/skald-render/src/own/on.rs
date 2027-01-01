use super::{ShaderFile, Shelf};
use crate::MaterialDesc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct On {
    pub land: bool,
    pub terrain: bool,
    pub things: bool,
    pub veils: bool,
    pub paints: bool,
}
impl Default for On {
    fn default() -> Self {
        Self::ANY
    }
}
impl On {
    pub const ANY: Self = Self { land: true, terrain: true, things: true, veils: true, paints: false };
    pub const NONE: Self = Self { land: false, terrain: false, things: false, veils: false, paints: false };
    pub fn of(file: &str, mats: &[(String, MaterialDesc)]) -> Self {
        let mut on = Self::NONE;
        for m in mats.iter().map(|m| &m.1).filter(|m| m.decal.is_none()) {
            if m.shader.as_deref().is_some_and(|s| s.split(':').next() == Some(file)) {
                *match (m.ground, &*m.special) {
                    (true, _) => &mut on.land,
                    (_, "terrain") => &mut on.terrain,
                    _ if m.veil.is_some() => &mut on.veils,
                    _ => &mut on.things,
                } = true;
                on.paints |= m.shader_paints;
            }
        }
        on
    }
    pub fn any(self) -> bool {
        self.solid() || self.veils
    }
    pub(super) fn solid(self) -> bool {
        self.land || self.terrain || self.things
    }
    pub(super) fn rank(self) -> u8 {
        match (self.terrain, self.things) {
            _ if !self.solid() => 0,
            (false, false) => 1,
            (true, false) => 2,
            (true, true) => 3,
            (false, true) => 4,
        }
    }
}
impl ShaderFile {
    pub fn worn(mut self, mats: &[(String, MaterialDesc)]) -> Self {
        self.on = On::of(&self.name, mats);
        self
    }
}
impl Shelf {
    pub fn covers(&self, mats: &[(String, MaterialDesc)]) -> bool {
        let lacks = |has: On, needs: On| {
            let [has, needs] = [has, needs].map(|o| [o.land, o.terrain, o.things, o.veils, o.paints]);
            needs.into_iter().zip(has).any(|(needs, has)| needs && !has)
        };
        !self.shaders.iter().any(|s| lacks(s.on, On::of(s.parts().0, mats)))
    }
    pub fn suits(&self, mats: &[(String, MaterialDesc)]) -> bool {
        self.shaders.iter().all(|s| s.on == On::of(s.parts().0, mats))
    }
}

#[test]
fn only_programs_that_know_a_painter_say_so() {
    const SEEN: &str = "void surface(inout Surface s, Point p, Values v) {}";
    const PLAIN: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) {}";
    let mats = |shader_paints, ground| {
        let fern = MaterialDesc { shader: Some("fern".into()), shader_paints, ..Default::default() };
        let soil = MaterialDesc { shader: Some("soil".into()), ground, ..Default::default() };
        [("fern".to_string(), fern), ("soil".to_string(), soil)]
    };
    let read = |text: &str, mats: &[(String, MaterialDesc)]| {
        let file = |name: &str| {
            let f = ShaderFile { name: name.into(), path: name.into(), label: name.into(), text: None, on: On::NONE };
            (f.worn(mats), text.to_string())
        };
        Shelf::read(["fern", "soil"].map(file).into())
    };
    let of = |text, shader_paints| {
        let own = read(text, &mats(shader_paints, true)).own().unwrap();
        ["own_resolve.slang", "own_land.slang", "own_rt.slang"].map(|f| super::blows(&own, f))
    };
    assert_eq!(
        [of(SEEN, true), of(PLAIN, true), of(SEEN, false)],
        [[true, false, true], [true, false, false], [false; 3]]
    );
    let [with, without] = [true, false].map(|k| read(SEEN, &mats(k, false)));
    assert!(with.covers(&mats(false, false)) && !with.suits(&mats(false, false)));
    assert!(!without.covers(&mats(true, false)), "its programs would paint over the texture");
}
#[test]
fn a_shader_stands_only_where_a_material_needs_it() {
    let mat = |shader: &str, special: &str, ground: bool| {
        let d = MaterialDesc { shader: Some(shader.into()), special: special.into(), ground, ..Default::default() };
        (format!("{shader} {special}"), d)
    };
    let mats = [
        mat("snow", "terrain", false),
        mat("rock:wet", "", false),
        mat("rock", "", false),
        mat("moss", "", false),
        mat("moss", "terrain", false),
        mat("meadow", "", true),
        mat("gravel", "", true),
        mat("gravel", "", false),
        ("glow".into(), MaterialDesc { veil: Some(Default::default()), ..mat("glow", "", false).1 }),
    ];
    let all = ["snow", "rock", "moss", "meadow", "gravel", "nobody", "glow"].map(|f| {
        let on = On::of(f, &mats);
        ([on.land, on.terrain, on.things, on.veils], on.rank())
    });
    let want = [
        ([false, true, false, false], 2),
        ([false, false, true, false], 4),
        ([false, true, true, false], 3),
        ([true, false, false, false], 1),
        ([true, false, true, false], 4),
        ([false; 4], 0),
        ([false, false, false, true], 0),
    ];
    assert_eq!(all, want);
}
