//! Haltungen für die Fortbewegung. Sie sind eingebaut, eine gleichnamige Animation der Figur geht vor.
use crate::anim::{Clip, ClipSet, motion::Libs};
use std::sync::{Arc, OnceLock};

const FILE: &str = include_str!("../../anims/traverse.toml");

/// `name` aus den Animationen der Figur, sonst die eingebaute
pub fn find(own: &ClipSet, name: &str) -> Option<Arc<Clip>> {
    static SET: OnceLock<ClipSet> = OnceLock::new();
    let set = SET.get_or_init(|| ClipSet::parse(FILE, "traverse.toml", &Libs::default()).expect("built-in animations"));
    own.0.get(name).or_else(|| set.0.get(name)).cloned()
}
/// Wie sehr das Wasser jemanden in dieser Haltung trägt, 0..1
pub fn afloat(name: &str) -> f32 {
    match name {
        "tr_breast" | "tr_float" => 1.0,
        "tr_crawl" => 0.7,
        "tr_tread" => 0.85,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_pose_exists() {
        let none = ClipSet(Default::default());
        for n in [
            "tr_vault",
            "tr_mantle",
            "tr_leap",
            "tr_jump",
            "tr_fall",
            "tr_land",
            "tr_hang",
            "tr_dangle",
            "tr_climb",
            "tr_rope",
            "tr_swing",
            "tr_throw",
            "tr_crawl",
            "tr_tread",
            "tr_breast",
            "tr_float",
            "tr_balance",
            "tr_slide",
            "tr_squeeze",
        ] {
            assert!(find(&none, n).is_some(), "{n}");
        }
    }
}
