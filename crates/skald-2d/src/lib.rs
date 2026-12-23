//! Die 2D-Seite von Skald, soweit sie ohne Grafikkarte auskommt: Leinwand und Ebenen, Bilder mit Bewegungen, Kacheln,
//! Körper, Kamera. Jede Datei beschreibt ein Thema und seine Schlüssel im Text, docs/en/2d.md erklärt sie von außen.
//! Die Welt aus `skald-core` benutzt das alles in `flat/`, gezeichnet wird es in `skald-render/src/flat/`.
mod air;
mod anim;
mod aseprite;
mod atlas;
mod body;
mod canvas;
mod clip;
mod follow;
mod glide;
mod look;
mod mover;
mod paper;
mod pool;
mod relief;
mod sheet;
mod space;
mod sprite;

pub mod de;
pub mod puppet;
pub mod solid;
pub mod tiles;

pub use air::{AirDesc, AirKind};
pub use anim::Player;
pub use atlas::{Atlas, Cell};
pub use body::{BodyDesc, BodyKind, BodyShape, JointDesc, JointKind};
pub use canvas::{Back, CanvasDesc, LayerDesc, Sort, Style, SunDesc};
pub use clip::{Clip, ClipDesc, Frames};
pub use follow::{Follow, FollowDesc, inside};
pub use look::LookDesc;
pub use mover::Mover;
pub use paper::Paper;
pub use pool::{Pool, PoolDesc};
pub use relief::Relief;
pub use sheet::{ENDINGS, Sheet, SheetDesc};
pub use space::{KeptSpace, Space};
pub use sprite::{Blend, Facing, SpriteDesc, named};
