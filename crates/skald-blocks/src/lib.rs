//! Welten aus Blöcken, ein Meter je Block: entstehen aus einer Textdatei, ohne Rand in der Breite, und ändern sich im
//! Spiel. Weiß nichts von Grafik, Physik und Skripten. Die Engine fragt nur: Was steht hier, wie sieht dieses Stück aus,
//! wogegen stößt man, was trifft dieser Strahl?
//!
//! [`BlocksDesc`]: was in `blocks/<name>.toml` steht. [`Maker`]: rechnet daraus jedes Stück, immer gleich.
//! [`Stand`]: die Welt eines Spiels, also der Maker und alles, was sich seitdem änderte. [`net`]: Netze der Stücke.
//! [`play`]: was ein Spiel braucht, um darin zu gehen, zu graben und nass zu werden.
pub mod cell;
pub mod desc;
pub mod make;
pub mod net;
mod noise;
pub mod play;
mod stand;
mod stock;
#[cfg(test)]
mod tests;
mod wire;

pub use cell::{AIR, Cell, EDGE, Key};
pub use desc::BlocksDesc;
pub use make::{Body, Maker};
pub use stand::{Change, Edits, Marks, Near, Piece, Stand};
pub use stock::{Kind, Shape, Stock};
pub use wire::Wire;
