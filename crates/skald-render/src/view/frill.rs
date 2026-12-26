use super::{AIR_CLOUDS, AIR_WEATHER, Brush, View};
use crate::WaterSet;
use std::sync::{Arc, LazyLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frill {
    Stars,
    Weather,
    Water,
    Clouds,
    Glow,
    Light,
    Extras,
    Plants,
    Quality,
}
struct About {
    frill: Frill,
    word: &'static str,
    said: &'static str,
    steps: &'static [&'static str],
}
const fn about(frill: Frill, word: &'static str, said: &'static str, steps: &'static [&'static str]) -> About {
    About { frill, word, said, steps }
}
const NEEDED: [&str; 10] =
    ["ui", "menu", "lay_over", "interface", "window", "editor", "upload", "pick", "mask", "pictures"];
const ALL: [About; 9] = [
    about(Frill::Stars, "stars", "leaves out the stars", &["stars"]),
    about(Frill::Weather, "weather", "leaves out rain and snow", &["particles"]),
    about(Frill::Water, "water", "leaves out the water", &["water", "wave_tile"]),
    about(
        Frill::Clouds,
        "clouds",
        "leaves out the clouds",
        &["clouds", "cloud maps", "cloud_big", "cloud_fine", "cloud_plan", "dome_part", "dark_part"],
    ),
    about(Frill::Glow, "glow", "leaves out reflected light", &["glow", "pack", "shrink", "cascade", "collect"]),
    about(Frill::Light, "light", "leaves out light and shadow of 2D scenes", &["light", "clear", "cast"]),
    about(Frill::Extras, "extras", "leaves out sparks, water, mist and own shaders of 2D scenes", &["sprites"]),
    about(Frill::Plants, "plants", "leaves out scattered plants and stones", &["portraits", "shrink_sheet"]),
    about(Frill::Quality, "quality", "draws with the quality low, whatever the settings say,", &[]),
];

impl Frill {
    fn about(self) -> &'static About {
        &ALL[self as usize]
    }
    pub fn word(self) -> &'static str {
        self.about().word
    }
    pub fn said(self) -> &'static str {
        self.about().said
    }
    pub const EVERY: [Self; 9] = [
        Self::Stars,
        Self::Weather,
        Self::Water,
        Self::Clouds,
        Self::Glow,
        Self::Light,
        Self::Extras,
        Self::Plants,
        Self::Quality,
    ];
    pub fn from_word(word: &str) -> Option<Self> {
        ALL.iter().find(|a| a.word == word).map(|a| a.frill)
    }
    pub fn of_step(step: &str) -> Option<Self> {
        if NEEDED.contains(&step) {
            return None;
        }
        Some(ALL.iter().find(|a| a.steps.contains(&step)).map_or(Self::Quality, |a| a.frill))
    }
}
impl View {
    pub fn leave_out(&mut self, all: &[Frill]) {
        static DRY: LazyLock<Arc<WaterSet>> = LazyLock::new(Default::default);
        for f in all {
            let (air, flat) = (&mut self.air.gpu, self.flat.as_mut());
            match f {
                Frill::Stars => air.stars = 0.0,
                Frill::Clouds => air.on &= !AIR_CLOUDS,
                Frill::Water => self.water = DRY.clone(),
                Frill::Weather => {
                    air.on &= !AIR_WEATHER;
                    self.env.snowfall = 0.0;
                }
                Frill::Glow => flat.into_iter().for_each(|w| w.bounce = 0.0),
                Frill::Light => flat.into_iter().for_each(|w| w.lit = false),
                Frill::Extras => {
                    let kept = |b: Brush| matches!(b, Brush::Plain | Brush::Multiply);
                    flat.into_iter().for_each(|w| w.runs.retain(|r| kept(r.brush)));
                }
                Frill::Plants => self.fields.clear(),
                Frill::Quality => {}
            }
        }
    }
}

#[test]
fn every_frill_has_a_word_and_is_found_by_its_steps() {
    assert_eq!(Frill::EVERY, ALL.each_ref().map(|a| a.frill));
    for a in &ALL {
        assert_eq!((a.frill.word(), Frill::from_word(a.word)), (a.word, Some(a.frill)));
        assert!(a.steps.iter().all(|s| Frill::of_step(s) == Some(a.frill)), "{}", a.word);
    }
    assert_eq!(["shade_plain", "geometry"].map(Frill::of_step), [Some(Frill::Quality); 2]);
    assert_eq!(["menu", "interface", "upload"].map(Frill::of_step), [None; 3]);
    assert_eq!(Frill::from_word("everything"), None);
}
