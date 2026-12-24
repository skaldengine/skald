//! Knochenbewegungen im Spiel: Aufnahmen, Mischräume, Zustände und Bewegungssuche liefern Haltungen (`PoseSource`).
//! [`Motion`] legt sie übereinander, gleicht Wechsel mit Trägheit aus, stellt die Füße fest und führt die Hände.
//! Text-Animationen (`Pose`) laufen daneben und mischen sich beliebig darunter und darüber.
mod alive;
mod bake;
mod body;
mod clip;
mod crowd;
mod explain;
mod feet;
mod hands;
mod hang;
mod heel;
mod inertia;
mod keys;
mod libs;
mod map;
mod mask;
pub mod matching;
mod mixer;
mod moves;
mod rail;
mod reach;
mod show;
mod solve;
mod source;
mod warp;

pub use bake::bake;
pub use body::Aim;
pub(super) use body::swing;
pub use clip::{BoneClip, ball, flip, soles};
pub use crowd::{Crowd, Gift};
pub use hands::{Muzzle, Reach};
pub use libs::Libs;
pub use map::RigMap;
pub use mask::Mask;
pub use mixer::{Motion, Overlay, wrap_rad};
pub use moves::{BodyDesc, Facts, Moves, Round, Single};
pub(super) use reach::reached;
pub use show::Mark;
pub use source::{Drive, Go, Limb, Playing, PoseSource, Report, SoleState};
pub use warp::Warp;
