mod features;
mod follow;
mod search;
mod table;
#[cfg(test)]
mod tests;

pub use features::{Row, apart, body};
pub use follow::Follow;
pub use table::{MatchDesc, Table};

pub const AHEAD: [f32; 3] = [0.33, 0.67, 1.0];
pub const WIDTH: usize = 32;
pub const USED: usize = 27;
pub const HIPS: usize = 12;
pub const BODY: usize = 15;
