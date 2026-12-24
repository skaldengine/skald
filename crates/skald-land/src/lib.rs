//! Landschaften aus Textdateien: Form, Boden, Flüsse, Straßen, Bewuchs. Weiß nichts von Grafik und Physik, die Engine
//! fragt nur: Wie hoch ist es hier, woraus besteht es, was wächst da, wie sieht diese Kachel aus?
//!
//! [`Land`] ist der Anfang. [`desc`]: was in den Dateien steht. [`Way`]: Linien, auf denen man fahren kann.
pub mod desc;
pub mod dig;
mod field;
pub mod flora;
mod image;
mod land;
mod line;
mod mask;
mod noise;
mod shape;
pub mod sheet;
pub mod tile;
pub mod tools;
mod volume;
mod way;

pub use desc::{LandDesc, SplineDesc};
pub use dig::{Dig, Dug};
pub use field::Field;
pub use flora::{Flora, Plant};
pub use land::{Carpet, Keep, Land, Paint, Sources, Use, lean};
pub use line::{Line, River};
pub use mask::{Facts, Mask};
pub use shape::Lake;
pub use sheet::{Sheet, Stand};
pub use volume::{Shell, Volume};
pub use way::{Near, STEP, Spot, Way};
