//! Kacheln: ein Satz aus `tiles/<name>.toml`, Karten aus Text, aus Tiled oder LDtk, Übergänge nach Regeln, und was
//! an ihnen fest ist.
mod auto;
mod cells;
mod drawn;
mod grid;
mod ldtk;
mod map;
mod path;
mod press;
mod set;
mod shape;
mod tile;
mod tiled;

pub use auto::{Auto, DecoDesc, Fill, RuleDesc, near};
pub use drawn::{classes, is_drawn, open};
pub use grid::{Grid, GridKind, corners};
pub use map::{Cell, MapDesc, TileMap};
pub use path::{Walk, way};
pub use set::{SetDesc, TileDesc, TileSet};
pub use shape::{Edge, Shape, edges, solids, triangles};
pub use tile::Tile;
pub use tiled::{Read, Tiled, TiledLayer, TiledThing};
