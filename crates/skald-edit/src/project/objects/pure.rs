use super::{Stage, stage::OLD};
use crate::text::Block;
use anyhow::{Result, bail, ensure};
use std::sync::Arc;

fn old(blocks: &[Arc<Block>]) -> Option<&str> {
    blocks.iter().filter(|b| b.list).map(|b| b.key.as_str()).find(|key| OLD.contains(key))
}

pub(in crate::project) fn one_form(file: &str, there: &[Arc<Block>], new: &[Arc<Block>]) -> Result<()> {
    if Stage::of(file).is_none() {
        return Ok(());
    }
    let has_object = |blocks: &[Arc<Block>]| blocks.iter().any(|b| b.is_object());
    if let Some(key) = old(new).filter(|_| has_object(there)) {
        let with = if key == "entity" { String::new() } else { format!(" with '{key}'") };
        bail!(
            "{file} is made of objects and would not load any more with a [[{key}]] in it. Add an [[object]]{with} instead"
        );
    }
    ensure!(
        !has_object(new) || old(there).is_none(),
        "{file} is still written in the old form and would not load any more with an object in it. Turn it into \
         objects first. Run: skald upgrade --objects"
    );
    Ok(())
}
