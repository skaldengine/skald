use super::{ShaderFile, Shelf};
use crate::MaterialDesc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct On {
    pub land: bool,
    pub terrain: bool,
    pub things: bool,
    pub veils: bool,
}
impl Default for On {
    fn default() -> Self {
        Self::ANY
    }
}
impl On {
    pub const ANY: Self = Self { land: true, terrain: true, things: true, veils: true };
    pub const NONE: Self = Self { land: false, terrain: false, things: false, veils: false };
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
            let [has, needs] = [has, needs].map(|o| [o.land, o.terrain, o.things, o.veils]);
            needs.into_iter().zip(has).any(|(needs, has)| needs && !has)
        };
        !self.shaders.iter().any(|s| lacks(s.on, On::of(s.parts().0, mats)))
    }
    pub fn suits(&self, mats: &[(String, MaterialDesc)]) -> bool {
        self.shaders.iter().all(|s| s.on == On::of(s.parts().0, mats))
    }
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
