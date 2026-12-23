//! Knochenbewegungen im Spiel: Aufnahmen, Mischräume, Zustände und Bewegungssuche liefern Haltungen (`PoseSource`).
//! [`Motion`] legt sie übereinander, gleicht Wechsel mit Trägheit aus, stellt die Füße fest und führt die Hände.
//! Text-Animationen (`Pose`) laufen daneben und mischen sich beliebig darunter und darüber.
mod bake;
mod clip;
mod feet;
mod hands;
mod inertia;
mod keys;
mod libs;
mod map;
mod mask;
pub mod matching;
mod mixer;
mod moves;
mod show;
mod solve;
mod source;
mod warp;

pub use bake::bake;
pub use clip::{BoneClip, ball, flip, soles};
pub use hands::{Aim, Reach};
pub use libs::Libs;
pub use map::RigMap;
pub use mask::Mask;
pub use mixer::{Motion, Overlay, wrap_rad};
pub use moves::{Facts, Moves, Single};
pub use show::Mark;
pub use source::{Drive, Go, Limb, PoseSource, Report, SoleState};
pub use warp::Warp;
