use js_sys::{Function, Uint8Array};
use skald_core::files::user::{self, Change, Kept, Shelf};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Default)]
pub struct Keep {
    files: Vec<(String, Kept)>,
}
#[wasm_bindgen]
impl Keep {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }
    pub fn put(&mut self, name: String, bytes: Vec<u8>, when: f64) {
        self.files.push((name, Kept { bytes, when: when as u64 }));
    }
    pub fn begin(self, told: Function) {
        user::on(Box::new(Shelf::new(self.files, move |change| {
            let (name, bytes, when) = match change {
                Change::Put(name, k) => (name, Uint8Array::from(&k.bytes[..]).into(), JsValue::from(k.when as f64)),
                Change::Gone(name) => (name, JsValue::UNDEFINED, JsValue::UNDEFINED),
            };
            if let Err(e) = told.call3(&JsValue::NULL, &name.into(), &bytes, &when) {
                wasm_bindgen::throw_val(e);
            }
        })));
    }
}
