//! Knochengewichte so runden, wie das Modellformat sie haben will.

/// Vier Gewichte auf Bytes runden, Summe bleibt genau 255
pub fn weights(w: [f32; 4]) -> [u8; 4] {
    let s = w.iter().sum::<f32>().max(1e-9);
    let mut q = w.map(|x| (x / s * 255.0).round() as i32);
    let k = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap();
    q[k] += 255 - q.iter().sum::<i32>();
    q.map(|x| x.clamp(0, 255) as u8)
}
