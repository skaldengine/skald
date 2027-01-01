use super::{MaterialDesc, Resources, flags, own::OWN, rich::Reads};

fn keys(d: &MaterialDesc, reads: Reads) -> Vec<&'static str> {
    let (engine, special) = (!d.shader_paints, d.special.as_str());
    let textured = engine && !d.bare();
    let all = [
        (textured, "a.set"),
        (textured && d.a.depth > 0.0 && !d.a.uv && special != "terrain", "a.depth"),
        (engine && !d.cutout && d.a.relief > 0.0, "a.relief"),
        (d.b.is_some() && special != "runes", "b"),
        (!special.is_empty() && !(special == "road" && reads.road), "special"),
        (!d.layers.is_empty(), "layers"),
        (d.fabric.is_some(), "fabric"),
        (d.cloth, "cloth"),
        (engine && d.cutout, "cutout"),
        (d.wear.is_some_and(|k| k > 0.0), "wear"),
        (d.folds.is_some_and(|k| k > 0.0), "folds"),
        (d.moss > 0.0, "moss"),
        (d.pane > 0.0, "pane"),
    ];
    all.into_iter().filter(|k| k.0).map(|k| k.1).collect()
}

impl Resources {
    pub(crate) fn asks_for_more(&self, id: u32) -> Option<Vec<&'static str>> {
        let solid = self.own.of(id).is_some_and(|m| !m.veil && !m.sticker);
        let solid = solid && self.materials[id as usize].flags & (OWN | flags::GLASS) == OWN;
        let d = &self.descs[id as usize].1;
        solid.then(|| keys(d, self.reads(d)))
    }
    pub(crate) fn named(&self, id: u32) -> &(String, MaterialDesc) {
        &self.descs[id as usize]
    }
    pub(crate) fn every_named(&self) -> &[(String, MaterialDesc)] {
        &self.descs
    }
    pub(crate) fn takes_contact(&self, id: u32) -> bool {
        flags::contact(&self.descs[id as usize].1) > 0.0
    }
    pub(crate) fn takes_snow(&self, id: u32) -> bool {
        self.descs[id as usize].1.snow > 0.0
    }
    #[cfg(test)]
    pub(crate) fn is_smallest(&self, id: u32) -> bool {
        let m = &self.materials[id as usize];
        super::is_bare(m) && m.flags & flags::RICH == 0
    }
}
