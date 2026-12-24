//! Was in `tracks/<name>.toml` keine Straße ergibt, mit einem Satz dazu.
use super::desc::{Knot, TrackDesc};
use anyhow::{Result, ensure};

/// Länger ist keine Straße: Das Gitter darüber und ihr Netz sprengen sonst den Speicher, m
const LONG: f32 = 250_000.0;

impl TrackDesc {
    pub(super) fn check(&self) -> Result<()> {
        ensure!(self.width > 1.0, "width is in metres and has to be above 1");
        ensure!(self.shoulder >= 0.0 && self.blend >= 0.0, "shoulder and blend are in metres, 0 or above");
        for k in &self.kerb {
            ensure!(k.width > 0.02 && k.step > 0.0, "kerb: width and step are in metres and have to be above 0");
        }
        ensure!(self.patch.iter().all(|p| p.width > 0.0), "patch.width is in metres and has to be above 0");
        ensure!(self.grid.slots <= 1000, "grid.slots is at most 1000, this one has {}", self.grid.slots);
        Ok(())
    }
    pub(super) fn check_points(&self, knots: &[Knot]) -> Result<()> {
        for (i, k) in knots.iter().enumerate() {
            ensure!(k.width > 1.0, "points, point {}: width has to be above 1 m, it is {}", i + 1, k.width);
            ensure!(k.bank.abs() < 60.0, "points, point {}: bank is in degrees, below 60, it is {}", i + 1, k.bank);
        }
        let long: f32 = knots.windows(2).map(|w| (w[1].x - w[0].x).hypot(w[1].z - w[0].z)).sum();
        ensure!(long < LONG, "points: a track of {:.0} km is too long, 250 km is the most", long / 1000.0);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonsense_is_named_and_does_not_hang() {
        let ring = |more: &str, last: &str| {
            format!("columns = 'x z width bank'\n{more}\npoints = '''\n0 0\n0 -300\n200 -300\n{last}\n'''")
        };
        assert!(TrackDesc::parse(&ring("", "200 0")).is_ok());
        for (more, last, what) in [
            ("", "inf 0", "is not a number"),
            ("", "nan 0", "is not a number"),
            ("", "200 0 0", "width"),
            ("", "200 0 9 90", "bank"),
            ("", "9e8 0", "too long"),
            ("blend = inf", "200 0", "blend"),
            ("shoulder = -1", "200 0", "shoulder"),
        ] {
            let e = format!("{:#}", TrackDesc::parse(&ring(more, last)).unwrap_err());
            assert!(e.contains(what), "{more} {last}: {e}");
        }
    }
}
