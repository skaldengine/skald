use crate::{boot, place};
use skald_core::assets::Folder;
use skald_packages::docs::Page;

pub fn brought(named: Option<&str>) -> Vec<Page> {
    let pages = || {
        let here = place::Place::find(boot::home()?, &std::env::current_dir()?, named)?;
        anyhow::Ok(Folder::open(&here.root, here.game()?)?.packs.pages())
    };
    pages().unwrap_or_default()
}
