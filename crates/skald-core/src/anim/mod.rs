//! Figuren bewegen. Animationen sind Text: Statt Knochenwinkeln beschreibt man Ziele, also wo Hände,
//! Klinge, Füße und Hüfte sein sollen. Arme und Beine berechnet die Engine selbst, Füße treten auf
//! und bleiben stehen, Umhänge folgen der Bewegung.
//!
//! Achsen einer Figur: vorne = -z, rechts = +x, oben = +y. Winkel in Grad als [drehen, neigen, rollen].
mod animator;
mod arms;
mod beast;
mod clip;
mod clip_file;
mod cloth;
mod free;
mod gait;
mod layers;
mod legs;
mod math;
mod pose;
mod rig;
mod saddle;
mod shift;
mod torso;
mod tread;

pub use animator::{Animator, Footfall, Input, Line};
pub use beast::{BeastDesc, Plan, SeatDesc, parse as parse_beast};
pub use clip::{Clip, ClipSet, EventDesc};
pub use clip_file::{ClipDesc, KeyDesc};
pub use math::{FWD, spring};
pub use pose::Pose;
pub use rig::{Free, Rig};
pub use saddle::Ride;
pub use shift::shift_bone;
pub use tread::Probe;
