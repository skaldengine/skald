use super::{Assets, stamp};
use crate::{
    files,
    scene::object::Known,
    script::{Found, gather},
};
use std::path::PathBuf;

impl Assets {
    pub(super) fn learn_components(&mut self) {
        let packs = self.packs.dirs().map(|d| d.join("components"));
        let dirs: Vec<PathBuf> = packs.chain([self.game.join("scripts/components")]).collect();
        let files = dirs.into_iter().flat_map(files::list);
        let now: Vec<_> = files.map(|f| (stamp(&f), f)).collect();
        if self.known.is_some() && self.components == now {
            return;
        }
        let Found { all, failed } = gather(&self.packs);
        Known { all, failed }.tell(&mut self.folder);
        self.components = now;
    }
}
