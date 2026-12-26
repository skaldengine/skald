use crate::page::{Stage, plain};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl Stage {
    pub fn lacks(&self) -> Option<String> {
        self.played().and_then(|r| r.lacks())
    }
    pub fn waits(&self) -> bool {
        self.played().is_some_and(|r| r.waits())
    }
    pub fn wants_picture(&self) -> Option<String> {
        self.played().and_then(|r| r.wants_picture())
    }
    pub fn picture(&mut self, slot: &str, px: Vec<u8>) {
        self.round(|r| r.picture(slot, px));
    }
    pub fn keep(&mut self) -> Result<(), JsError> {
        let mut done = Ok(());
        self.round(|r| done = r.keep());
        done.map_err(plain)
    }
}
