mod hands;
mod lex;
mod own;
mod parts;
mod spawn;

pub use lex::{comments, strings};
pub use own::moved;

use crate::text::Page;
use anyhow::Result;

pub fn convert(file: &str, page: &mut Page, vehicles: &[(String, String)]) -> Result<()> {
    if moved(file).is_some() {
        own::component(page)?;
    }
    parts::parts(page)?;
    spawn::spawn(page)?;
    hands::hands(page)?;
    own::requires(page, vehicles)
}
