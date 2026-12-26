use crate::round::HOME;
use js_sys::Uint8Array;
use skald_core::files::{self, Bytes, Manifest, Pack, Packs};
use std::{
    io::{Error, ErrorKind, Result},
    path::Path,
    sync::{Arc, OnceLock},
};
use wasm_bindgen::prelude::*;

static GAME: OnceLock<String> = OnceLock::new();

pub fn game() -> String {
    GAME.get().cloned().unwrap_or_default()
}

struct Outside(Uint8Array);
impl Bytes for Outside {
    fn len(&self) -> u64 {
        self.0.length() as u64
    }
    fn read_at(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let end = at.checked_add(out.len() as u64).filter(|end| *end <= self.len());
        let end = end.ok_or_else(|| Error::from(ErrorKind::UnexpectedEof))?;
        self.0.subarray(at as u32, end as u32).copy_to(out);
        Ok(())
    }
}
fn plain(e: impl std::fmt::Display) -> JsError {
    JsError::new(&format!("{e:#}"))
}

#[wasm_bindgen]
pub fn mount(game: &str) -> std::result::Result<(), JsError> {
    let m: Manifest = serde_json::from_str(game).map_err(plain)?;
    files::mount(Packs::awaiting(Path::new(HOME), &m)).map_err(plain)?;
    files::finish();
    GAME.set(m.game).ok();
    Ok(())
}
#[wasm_bindgen]
pub fn pack(name: &str, bytes: Uint8Array) -> std::result::Result<(), JsError> {
    Pack::from_bytes(name, Arc::new(Outside(bytes))).and_then(files::add).map_err(plain)
}
#[wasm_bindgen]
pub fn has_scene(name: &str) -> bool {
    files::has_scene(name)
}
