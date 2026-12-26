mod find;
mod hands;
mod keys;
mod lex;
mod own;
mod parts;
mod path;
mod spawn;
mod taken;

pub use lex::{Code, Sort, comments, strings};
pub use own::{moved, part};

use crate::{scene::Index, text::Page};
use anyhow::Result;

pub struct Known {
    pub vehicles: Vec<(String, String)>,
    pub index: Index,
    pub own: Vec<String>,
}

pub fn convert(file: &str, page: &mut Page, known: &Known) -> Result<()> {
    if let Some(name) = part(file) {
        if keys::ENGINE.contains(&name) {
            page.note(0, format!("the engine has a component '{name}' of its own, give this one another name"));
        }
        own::component(page)?;
    }
    parts::parts(page)?;
    spawn::spawn(page)?;
    keys::keys(page, &known.own)?;
    hands::hands(page)?;
    path::paths(page, &known.index)?;
    find::find(file, page, &known.index)?;
    own::requires(page, &known.vehicles)
}
