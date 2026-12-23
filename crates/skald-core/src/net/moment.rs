//! Welchen Augenblick jemand sah, in 32 Bit: Sechzehntel eines Schritts im Regal. Nach dreizehn Tagen beginnt die Zahl
//! von vorn, gemeint ist immer der Augenblick, der dem jetzigen am nächsten liegt.

const PART: f64 = 16.0;

/// 0 heißt: keiner
pub fn moment(steps: f64) -> u32 {
    if steps > 0.0 { ((steps * PART) as u64 as u32).max(1) } else { 0 }
}
/// Gegenstück dazu, `now` in Schritten
pub fn meant(at: u32, now: f64) -> Option<f64> {
    let n = (now.max(0.0) * PART) as u64;
    (at > 0).then(|| (n as i64 + at.wrapping_sub(n as u32) as i32 as i64) as f64 / PART)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_server_may_run_for_months() {
        for now in [100.0, 1e6, 268_435_455.9, 268_435_460.0, 7e9] {
            for ago in [0.0, 1.5, 60.0] {
                let at = meant(moment(now - ago), now).unwrap();
                assert!((at - (now - ago)).abs() <= 1.0 / PART, "{now} {ago} {at}");
            }
        }
        assert!(meant(0, 5e9).is_none() && moment(-3.0) == 0);
    }
}
