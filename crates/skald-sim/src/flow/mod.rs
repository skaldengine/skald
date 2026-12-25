mod field;
mod walk;

pub use field::{Field, open};
pub use walk::{Mover, age, walk};

use crate::{ground::Ground, table::Column, table::Type};
use glam::Vec2;
use serde::Deserialize;
use std::sync::Arc;

pub const GO: [&str; 2] = ["go_x", "go_z"];

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GoalDesc {
    pub r#where: Option<crate::rule::Formula>,
    pub pos: Option<[f32; 3]>,
    pub every: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Flow {
    pub field: Arc<Field>,
}
impl Flow {
    #[inline]
    pub fn at(&self, p: Vec2) -> Vec2 {
        self.field.dir(p)
    }
}
pub fn columns() -> [Column; 6] {
    let n = |n: &str| Column::new(n, Type::Number).fixed();
    [n(GO[0]), n(GO[1]), n("was_x"), n("was_z"), n("pace"), Column::new("order", Type::Whole).fixed()]
}
pub const GO_X: usize = crate::table::OWN;
pub const GO_Z: usize = GO_X + 1;
pub const WAS_X: usize = GO_X + 2;
pub const WAS_Z: usize = GO_X + 3;
pub const PACE: usize = GO_X + 4;
pub const ORDER: usize = GO_X + 5;

#[derive(Clone, Debug)]
pub struct Order {
    pub to: Vec2,
    pub field: Arc<Field>,
    pub many: u32,
}
pub fn fits(f: &Field, g: &Ground) -> bool {
    f.ground == Some(*g)
}
