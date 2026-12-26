use super::{Items, cook_models};
use anyhow::Result;
use skald_asset::Format;
use skald_core::{assets::Assets, files::Item};

impl Items {
    pub fn for_web(game: &str, a: &mut Assets) -> Result<Vec<Item>> {
        let need = a.needs(None)?;
        cook_models(a, &need)?;
        a.cook.table("font", Format::R8)?;
        let mut i = Self::default();
        i.texts(game, a)?;
        i.models(a, &need);
        i.all(vec![a.cook.cooked.join("font.skt")], "cache/cooked");
        i.sources(a)?;
        i.nets(a)?;
        i.sounds(a)?;
        i.fonts(a);
        i.speech(game, a)?;
        Ok(i.list())
    }
}
