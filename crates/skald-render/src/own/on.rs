use super::Shelf;
use crate::MaterialDesc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct On {
    pub land: bool,
    pub terrain: bool,
    pub things: bool,
}
impl Default for On {
    fn default() -> Self {
        Self::ANY
    }
}
impl On {
    pub const ANY: Self = Self { land: true, terrain: true, things: true };
    pub fn of(file: &str, mats: &[(String, MaterialDesc)]) -> Self {
        let mut on = Self { land: false, terrain: false, things: false };
        for m in mats.iter().map(|m| &m.1).filter(|m| m.decal.is_none()) {
            if m.shader.as_deref().is_some_and(|s| s.split(':').next() == Some(file)) {
                *match (m.ground, &*m.special) {
                    (true, _) => &mut on.land,
                    (_, "terrain") => &mut on.terrain,
                    _ => &mut on.things,
                } = true;
            }
        }
        if on.land || on.terrain || on.things { on } else { Self::ANY }
    }
    pub(super) fn rank(self) -> u8 {
        match (self.terrain, self.things) {
            (false, false) => 0,
            (true, false) => 1,
            (true, true) => 2,
            (false, true) => 3,
        }
    }
}
impl Shelf {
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
    ];
    let all = ["snow", "rock", "moss", "meadow", "gravel", "nobody"].map(|f| {
        let on = On::of(f, &mats);
        ([on.land, on.terrain, on.things], on.rank())
    });
    let want = [
        ([false, true, false], 1),
        ([false, false, true], 3),
        ([false, true, true], 2),
        ([true, false, false], 0),
        ([true, false, true], 3),
        ([true, true, true], 2),
    ];
    assert_eq!(all, want);
}
