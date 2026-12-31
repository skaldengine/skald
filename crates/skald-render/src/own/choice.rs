use super::{On, OwnShader, Shelf, text};
use anyhow::Result;
use skald_gpu::{Chosen, Own, ShaderPaths};
use std::{
    collections::BTreeSet,
    hash::{DefaultHasher, Hash, Hasher},
    sync::{Arc, Mutex, PoisonError},
};

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Worn {
    pub shaders: BTreeSet<String>,
    pub alone: bool,
}

pub struct Dressed {
    pub(crate) worn: Worn,
    pub(crate) shelf: Arc<Shelf>,
    pub(crate) own: Own,
}
impl Dressed {
    pub fn new(shelf: Arc<Shelf>, worn: Worn, paths: &ShaderPaths) -> Result<Self> {
        let own = shelf.own_for(Some(&worn), paths)?;
        Ok(Self { worn, shelf, own })
    }
}

pub(crate) fn bit(nr: u32) -> u128 {
    1 << (nr - 1).min(u128::BITS - 1)
}
fn file_of(names: &[&str]) -> &'static str {
    static KNOWN: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut h = DefaultHasher::new();
    names.hash(&mut h);
    let name = format!("own_resolve_{:016x}.slang", h.finish());
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(n) = known.get(&*name) {
        return n;
    }
    let name: &'static str = Box::leak(name.into_boxed_str());
    known.insert(name);
    name
}

impl Shelf {
    pub(crate) fn wears(&self, worn: &Worn) -> bool {
        self.shaders.iter().any(|s| s.is_solid() && worn.shaders.contains(&s.name))
    }
    pub(super) fn choose(&self, worn: &Worn) -> Option<(Self, Chosen)> {
        let has = |s: &OwnShader| worn.shaders.contains(&s.name);
        let solid = || self.shaders.iter().filter(|s| s.is_solid());
        if !self.wears(worn) || solid().all(|s| has(s) || s.does.decal) {
            return None;
        }
        let names: Vec<_> = solid().filter(|s| has(s) || s.does.decal).map(|s| s.name.as_str()).collect();
        let (mut few, mut knows) = (self.clone(), u128::MAX);
        for (k, s) in few.shaders.iter_mut().enumerate().filter(|(_, s)| s.is_solid() && !has(s) && !s.does.decal) {
            s.on = On::NONE;
            knows &= !bit(k as u32 + 1);
        }
        Some((few, Chosen { file: file_of(&names), knows }))
    }
    pub(crate) fn own_for(&self, worn: Option<&Worn>, paths: &ShaderPaths) -> Result<Own> {
        let whole = self.own()?;
        let Some((few, chosen)) = worn.and_then(|w| self.choose(w)) else { return Ok(whole) };
        let mut own = whole.clone();
        text::few(&few, chosen.file, &mut own)?;
        own.chosen = Some(chosen);
        if !skald_files::finished() {
            return Ok(own);
        }
        let there = ShaderPaths { own: Arc::new(own), ..paths.clone() };
        let shipped = there.is_shipped(chosen.file, &text::STEPS);
        Ok(if shipped { Arc::unwrap_or_clone(there.own) } else { whole })
    }
}

#[cfg(test)]
mod tests {
    use super::{super::ShaderFile, *};

    const PLAIN: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) {}";
    const MOVES: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) {}\n\
                         float3 move(Point p, Values v) { return 0; }";
    const SEEN: &str = "void surface(inout Surface s, Point p, Values v) {}";
    const STAIN: &str = "void decal(inout Surface s, Point p, Values v) {}";

    fn shelf(all: &[(&str, &str)]) -> Shelf {
        let file = |(name, text): &(&str, &str)| {
            let on = On { things: true, ..On::NONE };
            let f = ShaderFile { name: name.to_string(), path: name.into(), label: name.to_string(), text: None, on };
            (f, text.to_string())
        };
        Shelf::read(all.iter().map(file).collect())
    }
    fn game() -> Shelf {
        shelf(&[("bark", PLAIN), ("curb", PLAIN), ("flag", MOVES), ("moss", PLAIN), ("ice", SEEN), ("stain", STAIN)])
    }
    fn worn(names: &[&str]) -> Worn {
        Worn { shaders: names.iter().map(|n| n.to_string()).collect(), alone: false }
    }
    fn paths() -> ShaderPaths {
        let [src, ready, spirv, driver, slangc] = Default::default();
        ShaderPaths { own: Default::default(), src, ready, spirv, driver, slangc, blank: false }
    }
    fn own(s: &Shelf, names: &[&str]) -> Own {
        s.own_for(Some(&worn(names)), &paths()).unwrap()
    }
    fn known<'a>(o: &'a Own, s: &'a Shelf) -> Vec<&'a str> {
        let file = o.chosen.unwrap().file.replace("own_resolve", "own_game_things");
        let has = |s: &&OwnShader| o.made[&file].contains(&format!("namespace {} ", s.space()));
        s.shaders.iter().filter(has).map(|s| s.name.as_str()).collect()
    }

    #[test]
    fn a_scene_gets_a_program_with_its_own_shaders_only() {
        let s = game();
        let forest = own(&s, &["bark", "moss"]);
        assert_eq!(known(&forest, &s), ["stain", "bark", "moss"], "a decal can fall onto everything");
        let knows = |o: &Own, name: &str| o.chosen.unwrap().knows & bit(s.find(name).unwrap().0) != 0;
        let all = ["bark", "moss", "stain", "curb", "flag", "ice"];
        assert_eq!(all.map(|n| knows(&forest, n)), [true, true, true, false, false, false]);
        let text = &forest.made[forest.chosen.unwrap().file];
        assert!(text.contains("void resolve_own(") && text.contains("void resolve_own_large("));
        assert!(!text.contains("OWN_MOVES") && forest.made["own_resolve.slang"].contains("OWN_MOVES"));
    }
    #[test]
    fn the_numbers_of_shaders_are_the_same_in_every_program() {
        let s = game();
        let o = own(&s, &["bark", "moss"]);
        let file = o.chosen.unwrap().file.replace("own_resolve", "own_game_things");
        for name in ["bark", "moss"] {
            let nr = s.find(name).unwrap().0;
            let case = |t: &str| {
                [format!("case {nr}: own::s_{name}::surface("), format!("if (nr == {nr}) own::s_{name}::surface(")]
                    .iter()
                    .any(|c| t.contains(c.as_str()))
            };
            assert!(case(&o.made[&file]) && case(&o.made["own_game_things.slang"]), "{name}");
        }
    }
    #[test]
    fn every_other_program_stays_as_it_was() {
        let s = game();
        let (whole, mut few) = (s.own().unwrap(), own(&s, &["bark"]));
        let file = few.chosen.take().unwrap().file;
        few.made.remove(file).unwrap();
        few.made.remove(&file.replace("own_resolve", "own_game_things")).unwrap();
        assert_eq!(few, whole);
    }
    #[test]
    fn two_scenes_with_the_same_shaders_share_one_program() {
        let s = game();
        let [a, b, c] = [&["bark", "moss"][..], &["moss", "bark", "sky"], &["bark", "curb"]].map(|n| own(&s, n));
        assert_eq!(a, b);
        assert_ne!(a.chosen.unwrap().file, c.chosen.unwrap().file);
    }
    #[test]
    fn a_scene_that_wears_everything_or_nothing_takes_the_program_of_the_game() {
        let s = game();
        assert_eq!(own(&s, &["bark", "curb", "flag", "ice", "moss"]).chosen, None);
        assert_eq!(own(&s, &["sky"]).chosen, None);
        assert_eq!(s.own_for(None, &paths()).unwrap(), s.own().unwrap());
    }
    #[test]
    fn a_shader_beyond_the_last_number_is_never_taken_for_known() {
        let names: Vec<_> = (0..140).map(|k| format!("s{k:03}")).collect();
        let s = shelf(&names.iter().map(|n| (n.as_str(), PLAIN)).collect::<Vec<_>>());
        let of = |n: usize| own(&s, &names[..n].iter().map(String::as_str).collect::<Vec<_>>()).chosen.unwrap().knows;
        assert_eq!(of(127) & bit(128), 0);
        assert_eq!(of(139) & bit(140), 0, "one of those that share the last bit is missing");
        assert!(of(127) & bit(127) != 0 && of(127) & bit(1) != 0);
    }
}
