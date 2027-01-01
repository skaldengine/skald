pub mod belt;
pub mod car;
pub mod desc;
pub mod measure;
pub mod pilot;
pub mod probe;
pub mod rating;
pub mod street;
pub mod surface;
pub mod track;
pub mod tyre;

pub use car::{Air, Car, Pedals, State};
pub use desc::{CarDesc, Layout, Shift};
pub use rating::Rating;
pub use skald_wheel::Force;
pub use surface::{Ground, Spot, Surface, Surfaces};

pub const G: f32 = 9.81;
pub const RATE: f32 = 480.0;

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn along(points: &[[f32; 2]], x: f32) -> f32 {
    let i = points.partition_point(|p| p[0] <= x);
    match (i.checked_sub(1).map(|k| points[k]), points.get(i)) {
        (Some(a), Some(b)) => a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]).max(1e-6),
        (Some(a), None) => a[1],
        (None, Some(b)) => b[1],
        _ => 0.0,
    }
}
