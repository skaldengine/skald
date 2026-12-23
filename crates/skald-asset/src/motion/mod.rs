//! Knochenbewegungen: ein gemeinsames Skelett, eine Haltung aus Drehungen und die gepackten Bibliotheken (`.skmo`).
//! Woher sie kommen (BVH, glTF), weiß `skald import`. Wie sie im Spiel gemischt werden, steht in `skald-core`.
mod bits;
mod library;
mod pose;
mod skeleton;
mod take;
#[cfg(test)]
mod tests;

pub use library::{LIBRARY_VERSION, Library};
pub use pose::BonePose;
pub use skeleton::{Human, Skeleton};
pub use take::{Mark, RawTake, Spot, Take};
