//! Verkehr in offener Welt: ein Netz aus Straßen mit Spuren und Kreuzungen, und Autos, die ihm folgen. Jedes ist hier nur
//! ein Punkt auf seiner Spur: Es hält Abstand, gewährt Vorfahrt, wartet an Ampeln und weicht aus. Das kostet so wenig, dass
//! alle immer unterwegs sind, auch wo niemand hinsieht. Was man davon sieht, entscheidet die Engine.
mod agent;
mod cross;
mod desc;
mod flow;
mod gate;
mod lanes;
mod lights;
mod meet;
mod net;
mod path;
mod route;
#[cfg(test)]
mod tests;
mod things;
mod turns;

pub use agent::{Agent, Kind, NONE};
pub use desc::{CrossDesc, LampsDesc, LayDesc, Rule, SortDesc, TrafficDesc, UseDesc};
pub use flow::{Flow, Note};
pub use lights::Light;
pub use net::{Arm, Lay, Link, LinkKind, Net, Node};
pub use path::Path;
pub use things::Thing;
