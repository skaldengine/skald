#[cfg(all(windows, feature = "device"))]
mod direct;
mod fake;
mod fit;
mod force;
mod guard;
mod helm;
mod hub;
mod kind;
mod learn;
mod name;
mod pilot;
mod probe;
mod raw;
mod rig;
mod watch;

pub use fake::{Fake, Motor};
pub use fit::{Fit, Profile, Tune, Turn};
pub use force::{Force, PLAYERS};
pub use guard::{MOST, RUNS};
pub use helm::Helm;
pub use hub::{Bus, Wheels};
pub use kind::{Kind, Role, claim, recognise};
pub use learn::{Goal, Learn, Learned};
pub use name::{check as check_name, label as name_label, names};
pub use pilot::{Order, STRONG, WEAK, Word};
pub use raw::{AXES, Found, Raw};
pub use rig::{Hold, Part, Rig};
