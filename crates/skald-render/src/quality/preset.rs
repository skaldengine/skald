use super::{Level, Quality, Rays};

pub const PRESETS: [&str; 5] = ["low", "medium", "high", "ultra", "cinematic"];

impl Quality {
    pub fn preset(name: &str) -> Option<Self> {
        let high = Self::default();
        Some(match name {
            "low" => Self {
                scale: 0.5,
                lod: 5.0,
                fade: 0.0,
                sharpen: 0.7,
                shadows: Rays::Half,
                indirect: Rays::Quarter,
                indirect_reach: 25.0,
                reflections: Rays::Quarter,
                reflection_reach: 40.0,
                reflection_rough: 0.3,
                hit_shadows: false,
                denoise: 3,
                fog: Level::Low,
                water: Level::Low,
                smoke: Level::Low,
                hair: Level::Low,
                weather: 0.5,
                particles: 0.4,
                plants: 0.45,
                grass: 6.0,
                masses_ms: 6.0,
                textures: 0.5,
                memory: 0.7,
                effects: Level::Low,
                ..high
            },
            "medium" => Self {
                scale: 0.59,
                lod: 3.2,
                sharpen: 0.6,
                indirect: Rays::Half,
                indirect_reach: 40.0,
                reflections: Rays::Half,
                reflection_reach: 60.0,
                reflection_rough: 0.45,
                fog: Level::Medium,
                water: Level::Medium,
                smoke: Level::Medium,
                hair: Level::Medium,
                weather: 0.75,
                particles: 0.7,
                plants: 0.75,
                masses_ms: 7.0,
                textures: 0.75,
                memory: 0.8,
                effects: Level::Medium,
                ..high
            },
            "high" => high,
            "ultra" => Self {
                scale: 0.77,
                lod: 1.5,
                sharpen: 0.45,
                indirect_reach: 100.0,
                reflection_reach: 160.0,
                reflection_rough: 0.75,
                bounces: 2,
                masses_ms: 12.0,
                fog: Level::Ultra,
                water: Level::Ultra,
                smoke: Level::Ultra,
                hair: Level::Ultra,
                weather: 1.4,
                textures: 1.25,
                effects: Level::Ultra,
                ..high
            },
            "cinematic" => Self {
                scale: 1.0,
                lod: 1.0,
                sharpen: 0.35,
                samples: 4,
                weather: 2.0,
                particles: 1.5,
                masses_ms: 0.0,
                textures: 1.5,
                memory: 0.88,
                ..Self::preset("ultra")?
            },
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_exist_and_get_heavier() {
        let all: Vec<_> = PRESETS.iter().map(|n| Quality::preset(n).unwrap()).collect();
        for w in all.windows(2) {
            assert!(w[0].scale < w[1].scale && w[0].lod > w[1].lod && w[0].fog <= w[1].fog);
            assert!(w[0].indirect <= w[1].indirect && w[0].plants <= w[1].plants);
            assert!(w[1].masses_ms == 0.0 || w[0].masses_ms < w[1].masses_ms, "0 means no limit");
        }
        assert_eq!(Quality::preset("high"), Some(Quality::default()));
        assert!(!Quality::default().sparse() && all[0].sparse() && all[1].sparse() && all[4].sparse());
        assert!(!all[3].sparse(), "a longer reach alone must not leave the fast way");
        assert!(all[0].grass > 0.0 && all[1..].iter().all(|q| q.grass == 0.0), "only the lowest ends the grass early");
        assert!(Quality::preset("extreme").is_none());
    }
}
