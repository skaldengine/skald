//! Himmel und Wetterlagen einer Szene als Text. Was daraus wird, steht in `skald-core/src/weather`.
mod desc;
mod states;

pub use desc::{OwnDesc, SkyDesc, SoundsDesc, WeatherDesc};
pub use states::{Lage, PRESETS, smooth};
