mod air;
mod body;
mod net;
mod quad;
mod sim;
#[cfg(test)]
mod tests;

pub use body::Cone;
pub use net::Net;
pub use sim::{Cloth, Env};

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ClothDesc {
    pub weight: f32,
    pub stiff: f32,
    pub stretch: f32,
    pub air: f32,
    pub follow: f32,
    pub thick: f32,
    pub rub: f32,
    pub room: f32,
    pub wide: f32,
    pub arms: f32,
}
impl Default for ClothDesc {
    fn default() -> Self {
        Self {
            weight: 0.5,
            stiff: 0.1,
            stretch: 0.0,
            air: 1.0,
            follow: 0.3,
            thick: 0.015,
            rub: 0.3,
            room: 0.9,
            wide: 0.5,
            arms: 0.0,
        }
    }
}
