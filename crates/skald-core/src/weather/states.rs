//! Wetterlagen: die mitgelieferten und wie eine in die andere übergeht.
use serde::{Deserialize, Serialize};

/// Eine Lage. `[weather.states.<name>]` ändert daran nur, was von der Vorlage abweicht.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Lage {
    /// Anteil des Himmels mit Wolken, 0 bis 1
    pub clouds: f32,
    /// 0 geschlossene Schicht, 0.5 Haufenwolken, 1 Gewittertürme
    pub kind: f32,
    pub density: f32,
    /// Schleierwolken in großer Höhe
    pub cirrus: f32,
    /// Stärke dessen, was fällt oder weht, 0 bis 1
    pub rain: f32,
    pub snow: f32,
    pub hail: f32,
    pub sand: f32,
    /// m/s, dazu der Anteil der Böen
    pub wind: f32,
    pub gust: f32,
    /// Dunst der Atmosphäre im Verhältnis zu `[sky]`
    pub haze: f32,
    /// Kommt zum Nebel aus `[env]` dazu
    pub fog: f32,
    /// Dichte der Nebelbank im Tal
    pub bank: f32,
    /// Blitze je Minute
    pub lightning: f32,
}
impl Default for Lage {
    fn default() -> Self {
        CLEAR
    }
}
const CLEAR: Lage = Lage {
    clouds: 0.0,
    kind: 0.5,
    density: 1.0,
    cirrus: 0.15,
    rain: 0.0,
    snow: 0.0,
    hail: 0.0,
    sand: 0.0,
    wind: 2.0,
    gust: 0.35,
    haze: 1.0,
    fog: 0.0,
    bank: 0.0,
    lightning: 0.0,
};
const OVERCAST: Lage =
    Lage { clouds: 0.86, kind: 0.22, density: 0.9, cirrus: 0.4, wind: 3.0, haze: 1.8, fog: 0.0008, ..CLEAR };
const STORM: Lage = Lage {
    clouds: 0.92,
    kind: 0.85,
    density: 1.5,
    cirrus: 0.7,
    rain: 1.0,
    wind: 11.0,
    gust: 0.8,
    haze: 3.0,
    fog: 0.0040,
    lightning: 9.0,
    ..CLEAR
};
pub const PRESETS: [(&str, Lage); 13] = [
    ("clear", CLEAR),
    ("fair", Lage { clouds: 0.46, cirrus: 0.28, wind: 2.5, ..CLEAR }),
    ("cloudy", Lage { clouds: 0.62, cirrus: 0.5, wind: 3.5, haze: 1.3, ..CLEAR }),
    ("overcast", OVERCAST),
    ("mist", Lage { clouds: 0.45, kind: 0.1, density: 0.6, wind: 0.8, haze: 3.0, fog: 0.003, bank: 0.022, ..CLEAR }),
    ("drizzle", Lage { rain: 0.28, wind: 2.5, haze: 2.4, fog: 0.0022, ..OVERCAST }),
    ("rain", Lage { rain: 0.65, clouds: 0.95, kind: 0.35, density: 1.2, wind: 5.0, haze: 2.6, fog: 0.003, ..OVERCAST }),
    ("storm", STORM),
    ("hail", Lage { rain: 0.35, hail: 1.0, lightning: 5.0, ..STORM }),
    ("snow", Lage { snow: 0.55, wind: 1.6, haze: 2.4, fog: 0.0035, ..OVERCAST }),
    ("blizzard", Lage { snow: 1.0, clouds: 1.0, wind: 14.0, gust: 0.7, haze: 5.0, fog: 0.022, ..OVERCAST }),
    ("sandstorm", Lage { sand: 1.0, wind: 15.0, gust: 0.6, haze: 9.0, fog: 0.028, cirrus: 0.0, ..CLEAR }),
    ("windy", Lage { clouds: 0.4, cirrus: 0.6, wind: 9.0, gust: 0.8, ..CLEAR }),
];

pub(super) fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
impl Lage {
    /// Wetter am Ort der Kamera, während die Front vorbeizieht: Erst kommt der Wind, dann die Wolken, zuletzt fällt
    /// etwas. Umgekehrt hört zuerst der Regen auf, dann reißt der Himmel auf.
    pub fn toward(&self, b: &Lage, t: f32) -> Lage {
        let at = |x: f32, y: f32, k: f32| x + (y - x) * k;
        let (sky, air, blow) = (smooth(0.25, 0.85, t), smooth(0.0, 0.8, t), smooth(0.05, 0.6, t));
        let falls = |x: f32, y: f32| at(x, y, if y > x { smooth(0.55, 1.0, t) } else { smooth(0.0, 0.60, t) });
        Lage {
            clouds: at(self.clouds, b.clouds, sky),
            kind: at(self.kind, b.kind, sky),
            density: at(self.density, b.density, sky),
            cirrus: at(self.cirrus, b.cirrus, sky),
            rain: falls(self.rain, b.rain),
            snow: falls(self.snow, b.snow),
            hail: falls(self.hail, b.hail),
            sand: falls(self.sand, b.sand),
            wind: at(self.wind, b.wind, blow),
            gust: at(self.gust, b.gust, blow),
            haze: at(self.haze, b.haze, air),
            fog: at(self.fog, b.fog, air),
            bank: at(self.bank, b.bank, air),
            lightning: at(self.lightning, b.lightning, smooth(0.35, 0.8, t)),
        }
    }
    pub(super) fn clouds_gpu(&self) -> [f32; 4] {
        [self.clouds.clamp(0.0, 1.0), self.kind.clamp(0.0, 1.0), self.density, self.cirrus]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rain_starts_late_and_ends_early() {
        let find = |n: &str| PRESETS.iter().find(|p| p.0 == n).unwrap().1;
        let (fair, storm) = (find("fair"), find("storm"));
        let up = fair.toward(&storm, 0.5);
        assert!(up.rain == 0.0 && up.wind > fair.wind + 4.0, "{up:?}");
        let down = storm.toward(&fair, 0.62);
        assert!(down.rain == 0.0 && down.clouds > fair.clouds + 0.1, "{down:?}");
        assert_eq!(fair.toward(&storm, 1.0), storm);
    }
}
