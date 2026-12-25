//! Faltung mit kurzen Filtern, das Herz des Kopfhörertons.

/// Länge der Kopfhörerfilter
pub const TAPS: usize = 96;

#[inline(always)]
fn body(h: &[f32; TAPS], x: &[f32], out: &mut [f32]) {
    let n = out.len();
    let x = &x[..n + TAPS - 1];
    // Vier Filterwerte auf einmal über den ganzen Block: So rechnet der Prozessor acht Ausgaben zugleich
    for k in (0..TAPS).step_by(4) {
        let (a, b, c, d) = (h[k], h[k + 1], h[k + 2], h[k + 3]);
        let s = TAPS - 1 - k;
        let (xa, xb, xc, xd) = (&x[s..s + n], &x[s - 1..s - 1 + n], &x[s - 2..s - 2 + n], &x[s - 3..s - 3 + n]);
        for i in 0..n {
            out[i] += a * xa[i] + b * xb[i] + c * xc[i] + d * xd[i];
        }
    }
}
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn wide(h: &[f32; TAPS], x: &[f32], out: &mut [f32]) {
    body(h, x, out);
}
/// Addiert `h * x` auf `out`. `x` beginnt mit den `TAPS - 1` Werten vor dem Block.
/// Mit und ohne breite Rechenwerke kommt dasselbe heraus, Bit für Bit.
#[allow(unsafe_code, reason = "avx2 is only called after asking for it")]
pub fn convolve(h: &[f32; TAPS], x: &[f32], out: &mut [f32]) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        return unsafe { wide(h, x, out) };
    }
    body(h, x, out);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn impulse_returns_the_filter() {
        let h: [f32; TAPS] = std::array::from_fn(|i| i as f32 + 1.0);
        let mut x = vec![0.0; TAPS - 1 + 128];
        x[TAPS - 1 + 5] = 1.0;
        let mut y = vec![0.0; 128];
        convolve(&h, &x, &mut y);
        assert_eq!(&y[..5], &[0.0; 5]);
        assert_eq!(&y[5..5 + TAPS], &h[..]);
        let mut z = vec![0.0; 128];
        body(&h, &x, &mut z);
        assert_eq!(y, z);
    }
}
