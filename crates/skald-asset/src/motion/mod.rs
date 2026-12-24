//! Knochenbewegungen: ein gemeinsames Skelett, eine Haltung aus Drehungen und die gepackten Bibliotheken (`.skmo`).
//! Woher sie kommen (BVH, glTF), weiß `skald import`. Wie sie im Spiel gemischt werden, steht in `skald-core`.
mod bits;
mod hands;
mod library;
mod pose;
mod skeleton;
mod take;
#[cfg(test)]
mod tests;
mod things;

pub use hands::{Digit, Hands, PARTS, SLOTS, digit, slot};
pub use library::{LIBRARY_VERSION, Library};
pub use pose::BonePose;
pub use skeleton::{Human, Skeleton};
pub use take::{Mark, RawTake, Spot, Take};
pub use things::{THINGS, Things};
