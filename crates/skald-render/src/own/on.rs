use super::Shelf;
use crate::MaterialDesc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum On {
    Ground,
    #[default]
    Both,
    Things,
}
impl On {
    pub fn of(file: &str, mats: &[(String, MaterialDesc)]) -> Self {
        let (mut ground, mut things) = (false, false);
        for m in mats.iter().map(|m| &m.1).filter(|m| m.decal.is_none() && !m.ground) {
            if m.shader.as_deref().is_some_and(|s| s.split(':').next() == Some(file)) {
                *if m.special == "terrain" { &mut ground } else { &mut things } = true;
            }
        }
        match (ground, things) {
            (true, false) => Self::Ground,
            (false, true) => Self::Things,
            _ => Self::Both,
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
    let mat = |shader: &str, special: &str| {
        let d = MaterialDesc { shader: Some(shader.into()), special: special.into(), ..Default::default() };
        (format!("{shader} {special}"), d)
    };
    let mats = [mat("snow", "terrain"), mat("rock:wet", ""), mat("rock", ""), mat("moss", ""), mat("moss", "terrain")];
    let all = ["snow", "rock", "moss", "nobody"].map(|f| On::of(f, &mats));
    assert_eq!(all, [On::Ground, On::Things, On::Both, On::Both]);
}
