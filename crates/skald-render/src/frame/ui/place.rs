use crate::UiFrame;

pub(super) struct Place<'a> {
    pub frame: Option<&'a UiFrame>,
    pub size: [f32; 2],
}
impl Place<'_> {
    pub fn put(&self, p: [f32; 2]) -> ([f32; 4], f32) {
        let size = self.size;
        let Some(f) = self.frame else {
            return ([p[0] / size[0] * 2.0 - 1.0, p[1] / size[1] * 2.0 - 1.0, 0.0, 1.0], 1.0);
        };
        let [x, y, z] = f.m.map(|m| m[0] * p[0] + m[1] * p[1] + m[2]);
        let pos = [x / size[0] * 2.0 - z, y / size[1] * 2.0 - z, 0.0, z];
        let turn = |top: f32, row: usize, n: usize| (f.m[row][n] * z - top * f.m[2][n]) / (z * z);
        let [a, b, c, d] = [turn(x, 0, 0), turn(x, 0, 1), turn(y, 1, 0), turn(y, 1, 1)];
        let near = (d.hypot(c) + b.hypot(a)) * 0.5 / (a * d - b * c).abs();
        (pos, if z > 0.0 && near.is_finite() { near.clamp(1e-4, 1e4) } else { 1.0 })
    }
}
pub(super) fn mix(a: [f32; 4], b: [f32; 4], k: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|n| a[n] + (b[n] - a[n]) * k)
}
