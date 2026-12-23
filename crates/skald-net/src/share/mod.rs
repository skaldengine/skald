//! Geteilter Zustand: Der Server hält ihn gerundet in einem Regal, jeder Mitspieler bekommt davon, was ihn angeht, als
//! Unterschied zu dem, was er nachweislich schon hat.
mod clock;
mod grid;
mod kind;
mod mirror;
mod plan;
mod press;
mod read;
mod shelf;
#[cfg(test)]
mod tests;
mod texts;
mod view;

pub use clock::Clock;
pub use kind::{Kind, Value};
pub use mirror::{Copy, Mirror, Span};
pub use plan::{Field, Plan};
pub use press::{Press, Queue, read_presses, write_presses};
pub use shelf::{Birth, Shelf, Thing};
pub use texts::Texts;
pub use view::{Eye, Tally, View};
