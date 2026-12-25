const TALL: f32 = 1000.0;
pub(crate) fn uneven(far: f32) -> f32 {
    if far >= TALL { 0.6 } else { 0.3 }
}
pub(crate) fn wider(far: f32, limit: f32, d: f32) -> f32 {
    if far >= TALL { 1.0 + 0.25 * ((d / (far * limit) - 0.4) / 0.6).clamp(0.0, 1.0) } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn far_crowns_fill_gaps() {
        let all = |d| wider(2000.0, 0.5, d);
        assert_eq!([all(300.0), all(700.0), all(1000.0), all(5000.0)], [1.0, 1.125, 1.25, 1.25]);
        assert_eq!(wider(300.0, 1.0, 300.0), 1.0, "low plants keep their width");
    }
}
