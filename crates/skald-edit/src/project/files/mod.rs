mod copy;
mod plan;
mod rules;
mod shelves;
mod target;
mod turn;
mod what;

pub use plan::{Guess, Place, Plan};
pub use shelves::{SHELVES, Shelf};
pub(super) use turn::Shift;
pub use what::What;

fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |p| p.0)
}
fn below<'p>(path: &'p str, folder: &str) -> Option<&'p str> {
    path.strip_prefix(folder)?.strip_prefix('/')
}
pub(super) fn moved(path: &str, from: &str, to: &str) -> Option<String> {
    if path == from {
        return Some(to.into());
    }
    below(path, from).map(|rest| format!("{to}/{rest}"))
}
