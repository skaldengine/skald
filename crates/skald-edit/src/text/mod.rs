//! Der Text einer Datei als Folge von Stücken. Was niemand anfasst, bleibt Zeichen für Zeichen stehen.
mod block;
mod exact;
mod format;
mod lines;
mod list;
mod parts;
mod path;
mod plain;
mod put;
mod rows;
mod scan;
mod words;

pub(crate) use block::Block;
pub(crate) use format::{key, write_value};
pub(crate) use lines::Style;
pub(crate) use path::Path;
pub(crate) use plain::{is_toml, sections};
pub(crate) use rows::{Line, Rows};
pub(crate) use scan::{Row, line, pieces};
pub(crate) use words::{Word, bot_scene, words};
