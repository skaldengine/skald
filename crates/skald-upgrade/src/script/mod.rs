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

use crate::text::Page;
use anyhow::Result;

pub fn convert(file: &str, page: &mut Page, vehicles: &[(String, String)], own: &[String]) -> Result<()> {
    if let Some(name) = part(file) {
        if keys::ENGINE.contains(&name) {
            page.note(0, format!("the engine has a component '{name}' of its own, give this one another name"));
        }
        own::component(page)?;
    }
    parts::parts(page)?;
    spawn::spawn(page)?;
    keys::keys(page, own)?;
    hands::hands(page)?;
    path::paths(page)?;
    own::requires(page, vehicles)
}
