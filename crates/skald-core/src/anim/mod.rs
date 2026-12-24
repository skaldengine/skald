//! Figuren bewegen. Animationen sind Text: Statt Knochenwinkeln beschreibt man Ziele, also wo Hände,
//! Klinge, Füße und Hüfte sein sollen. Arme und Beine berechnet die Engine selbst, Füße treten auf
//! und bleiben stehen, Umhänge folgen der Bewegung.
//!
//! Achsen einer Figur: vorne = -z, rechts = +x, oben = +y. Winkel in Grad als [drehen, neigen, rollen].
mod acts;
mod animator;
mod arms;
mod beast;
mod bounce;
mod breath;
mod clip;
mod clip_file;
mod cloth;
mod doll;
mod extra;
mod far;
mod frame;
mod free;
mod gait;
mod hold;
mod keep;
mod layers;
mod legs;
mod life;
mod math;
pub mod motion;
mod own;
mod pose;
mod rig;
mod rock;
mod saddle;
mod settle;
mod shift;
mod side;
mod skin;
mod torso;
mod tread;
mod wheel;

#[cfg(test)]
pub(crate) use acts::tests::climber;
pub use acts::{ActDesc, Acts, FITS, Pick, Push, Stance, Want, beat, beat_at, choose};
pub use animator::{Animator, Footfall, Input, Line};
pub use beast::{BeastDesc, Plan, SeatDesc, Tact, parse as parse_beast};
pub use bounce::Reins;
pub use clip::{Clip, ClipSet, EventDesc};
pub use clip_file::{ClipDesc, KeyDesc};
pub use doll::{Brace, DollPlan, Form, Part, RagdollDesc, Socket, Tumble, get_up};
pub use far::Stand;
pub use hold::{Grip, Hold};
pub use keep::Kept;
pub use life::{Area, Life, LifeDesc, Strain, kneel};
pub use math::{FWD, spring};
pub use own::Own;
pub use pose::Pose;
pub use rig::{Free, Rig};
pub use rock::Rock;
pub use saddle::Ride;
pub use shift::shift_bone;
pub use side::{Fists, Grasp, Side};
pub use tread::Probe;
pub use wheel::Rim;
