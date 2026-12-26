mod hands;
mod keys;
mod lex;
mod own;
mod parts;
mod spawn;
mod taken;

pub use lex::{Code, Sort, comments, strings};
pub use own::{moved, part};

use crate::text::Page;
use anyhow::Result;

pub fn convert(file: &str, page: &mut Page, vehicles: &[(String, String)], own: &[String]) -> Result<()> {
    if moved(file).is_some() {
        own::component(page)?;
    }
    parts::parts(page)?;
    spawn::spawn(page)?;
    keys::keys(page, own)?;
    hands::hands(page)?;
    own::requires(page, vehicles)
}
