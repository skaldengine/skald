//! Figuren bewegen. Animationen sind Text: Statt Knochenwinkeln beschreibt man Ziele, also wo Hände,
//! Klinge, Füße und Hüfte sein sollen. Arme und Beine berechnet die Engine selbst, Füße treten auf
//! und bleiben stehen, Umhänge folgen der Bewegung.
//!
//! Achsen einer Figur: vorne = -z, rechts = +x, oben = +y. Winkel in Grad als [drehen, neigen, rollen].
mod animator;
mod arms;
mod clip;
mod clip_file;
mod cloth;
mod free;
mod gait;
mod hold;
mod layers;
mod legs;
mod math;
pub mod motion;
mod pose;
mod rig;
mod rock;
mod settle;
mod shift;
mod torso;
mod tread;

pub use animator::{Animator, Footfall, Input, Line};
pub use clip::{Clip, ClipSet, EventDesc};
pub use clip_file::{ClipDesc, KeyDesc};
pub use hold::{Grip, Hold};
pub use math::{FWD, spring};
pub use pose::Pose;
pub use rig::{Free, Rig};
pub use rock::Rock;
pub use shift::shift_bone;
pub use tread::Probe;
