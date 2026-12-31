use crate::{AIR_WEATHER, AirGpu};

const LEAST: f32 = 0.0008;

pub(crate) fn lies(a: &AirGpu) -> bool {
    a.on & AIR_WEATHER != 0 && a.snow_depth > LEAST
}
pub(super) fn in_rays(a: &AirGpu) -> f32 {
    if !lies(a) {
        return 0.0;
    }
    let deep = a.snow_depth;
    ((deep * 26.0 - 0.21) * 0.5).clamp(0.0, 0.5) + ((deep - 0.05) * 0.7).clamp(0.0, 0.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn air(on: u32, snow_depth: f32) -> AirGpu {
        AirGpu { on, snow_depth, ..bytemuck::Zeroable::zeroed() }
    }
    fn step(a: f32, b: f32, x: f32) -> f32 {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
    #[test]
    fn a_mirror_shows_the_snow_where_the_ground_does() {
        for depth in [0.0, 0.004, 0.01, 0.05, 0.08, 0.15, 0.3, 0.6] {
            let snow = in_rays(&air(AIR_WEATHER, depth));
            let ground = |up: f32| (depth * step(0.58, 0.8, up) * 26.0 - 0.21).clamp(0.0, 1.0);
            let seen = |up: f32| step(1.02 - snow * 0.85, 1.22 - snow * 0.85, up);
            let bare =
                |f: &dyn Fn(f32) -> f32| (0..100i32).filter(|k| f(*k as f32 / 100.0) < 0.5).count().cast_signed();
            let (a, b) = (bare(&ground), bare(&seen));
            assert!((ground(1.0) - seen(1.0)).abs() < 0.06, "{depth} m on flat ground: {}", seen(1.0));
            assert!((a - b).abs() <= 4, "{depth} m: bare up to a slope of {b} % and not of {a} %");
        }
        assert_eq!(in_rays(&air(0, 0.3)), 0.0, "a scene without weather");
    }
}
