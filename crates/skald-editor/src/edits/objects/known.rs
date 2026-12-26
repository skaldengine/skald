use crate::editor::Editor;
use skald_core::{
    assets::Assets,
    scene::object::{Components, Known, Owner},
};
use std::{collections::BTreeSet, sync::Arc};

const FOLDER: &str = "scripts/components/";

impl Editor {
    pub fn know(&mut self, a: &mut Assets) {
        if std::mem::take(&mut self.sync.written) {
            a.learn_components();
        }
        let told = Known::of(&a.folder);
        if told.all.is_open() {
            return;
        }
        if self.docs.told.as_ref().is_none_or(|old| !Arc::ptr_eq(old, &told)) {
            let mine: BTreeSet<String> = self.docs.p.unsaved().into_keys().filter(|f| f.starts_with(FOLDER)).collect();
            let mut all = Components::engine();
            let theirs = told.all.iter().filter(|c| !mine.contains(&c.file));
            let own = self.docs.p.components.iter().filter(|c| c.from != Owner::Engine && mine.contains(&c.file));
            theirs.chain(own).cloned().for_each(|c| drop(all.add(c)));
            if self.docs.p.components != all {
                self.docs.p.components = all;
                self.docs.touched();
            }
            self.docs.told = Some(told.clone());
        }
        if self.docs.p.components != told.all {
            Known { all: self.docs.p.components.clone(), failed: told.failed.clone() }.tell(&mut a.folder);
            self.docs.told = Some(Known::of(&a.folder));
        }
    }
    pub fn failed_script(&self, component: &str) -> Option<String> {
        let file = format!("{component}.luau");
        self.docs.told.as_ref()?.failed.iter().find(|text| text.contains(&file)).cloned()
    }
}
