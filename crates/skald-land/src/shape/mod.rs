//! Die Schichten der Form. [`form`]: was an jeder Stelle für sich berechnet werden kann. Der Rest braucht das ganze
//! Land: Regen, Rutschen, Glätten, Flüsse, Seen.
mod bed;
mod drops;
mod form;
mod lake;
mod route;
mod slump;
mod steps;
mod streams;
mod strokes;

pub(crate) use bed::carve;
pub(crate) use drops::Drops;
pub(crate) use form::{Form, Ground};
pub use lake::Lake;
pub(crate) use lake::fill;
pub(crate) use route::{Ends, route};
pub(crate) use slump::slump;
pub(crate) use streams::{GULLY, Streams};
pub(crate) use strokes::Strokes;
