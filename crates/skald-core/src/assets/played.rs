use super::Assets;
use skald_scene::SceneDesc;
use std::collections::BTreeSet;

impl Assets {
    pub fn played(&self) -> Vec<String> {
        let mut all = self.list("scenes", "toml");
        let has_script = |s: &String| {
            let own = |d: SceneDesc| d.script.unwrap_or_else(|| format!("scripts/{s}.luau"));
            SceneDesc::head(self, s).map_or(true, |d| self.has(&own(d)))
        };
        let (whole, bare): (Vec<_>, Vec<_>) = all.iter().cloned().partition(has_script);
        if bare.is_empty() {
            return all;
        }
        let zones = |s: &String| SceneDesc::load(self, s).map(|d| d.zone).unwrap_or_default();
        let zones: BTreeSet<String> = whole.iter().flat_map(zones).map(|z| z.scene).collect();
        all.retain(|s| !zones.contains(s) || !bare.contains(s));
        all
    }
}
