#[allow(dead_code)]
#[path = "../../../../crates/skald-cli/src/engine/img.rs"]
mod img;
pub use img::Img;

pub mod measure {
    pub fn r2(v: f32) -> f64 {
        (v as f64 * 100.0).round() / 100.0
    }
}
