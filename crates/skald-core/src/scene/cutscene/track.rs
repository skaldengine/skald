//! Spuren einer Zwischenszene: `[[track]]` mit einer Art und Schlüsseln auf der Zeitachse. Jede Art hat ihre eigenen
//! Angaben, alles andere ist ein Fehler. Ein Editor kann jede Spur als Zeile und jeden Schlüssel als Punkt zeigen.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TrackDesc {
    /// Figur oder Ding: Animation, Weg, Blick, Stimmung
    Actor(Of<ActorKey>),
    /// Licht oder Leuchten eines Dings
    Light(Of<LightKey>),
    /// Werte aus `[env]`
    Env(Keys<EnvKey>),
    /// Zeitlupe
    Time(Keys<TimeKey>),
    /// Schwarzblende, 0 = schwarz
    Fade(Keys<FadeKey>),
    Sound(Keys<SoundKey>),
    Music(Keys<MusicKey>),
    Fx(Keys<FxKey>),
    Line(Keys<LineKey>),
    Event(Keys<EventKey>),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keys<K> {
    /// Name der Einstellung, mit der die Spur beginnt. Ohne Angabe läuft sie ab dem Anfang der Zwischenszene
    pub shot: Option<String>,
    pub key: Vec<K>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Of<K> {
    pub who: String,
    pub shot: Option<String>,
    pub key: Vec<K>,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ease {
    Smooth,
    Linear,
}
macro_rules! keys {
    ($($(#[$doc:meta])* $name:ident { $($(#[$fd:meta])* $f:ident: $t:ty),* $(,)? })*) => { $(
        $(#[$doc])*
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct $name { pub t: f32, $($(#[$fd])* pub $f: $t),* }
        impl At for $name { fn t(&self) -> f32 { self.t } }
    )* };
}
/// Etwas mit einem Zeitpunkt
pub trait At {
    fn t(&self) -> f32;
}
keys! {
    ActorKey {
        pos: Option<[f32; 3]>, yaw: Option<f32>, clip: Option<String>, base: Option<String>, look: Option<String>,
        mood: Option<String>, strength: Option<f32>, fade: Option<f32>, hold: Option<bool>, speed: Option<f32>,
        visible: Option<bool>,
    }
    LightKey { ease: Option<Ease>, power: Option<f32>, glow: Option<f32> }
    TimeKey { ease: Option<Ease>, scale: f32 }
    FadeKey { ease: Option<Ease>, value: f32 }
    SoundKey { name: String, at: Option<String>, vol: Option<f32>, pitch: Option<f32> }
    MusicKey { name: String, vol: Option<f32>, fade: Option<f32> }
    /// Teilchen an einem Ding oder einer Stelle
    FxKey {
        name: String, at: Option<String>, pos: Option<[f32; 3]>, offset: Option<[f32; 3]>, count: Option<u32>,
        up: Option<f32>, spread: Option<f32>, size: Option<f32>,
    }
    LineKey {
        who: Option<String>, text: String, secs: Option<f32>, voice: Option<String>,
        /// Fester Schlüssel für Übersetzung und Aufnahme
        id: Option<String>,
    }
    EventKey { name: String }
}
/// Beliebige Werte aus `[env]`, die Namen prüft `skald check`
#[derive(Deserialize)]
pub struct EnvKey {
    pub t: f32,
    pub ease: Option<Ease>,
    #[serde(flatten)]
    pub env: BTreeMap<String, toml::Value>,
}
impl At for EnvKey {
    fn t(&self) -> f32 {
        self.t
    }
}

impl TrackDesc {
    /// Einstellung, zu der die Spur gehört, und die Zeiten ihrer Schlüssel
    pub fn times(&self) -> (Option<&str>, Vec<f32>) {
        fn of<'a, K: At>(shot: &'a Option<String>, key: &[K]) -> (Option<&'a str>, Vec<f32>) {
            (shot.as_deref(), key.iter().map(At::t).collect())
        }
        match self {
            Self::Actor(k) => of(&k.shot, &k.key),
            Self::Light(k) => of(&k.shot, &k.key),
            Self::Env(k) => of(&k.shot, &k.key),
            Self::Time(k) => of(&k.shot, &k.key),
            Self::Fade(k) => of(&k.shot, &k.key),
            Self::Sound(k) => of(&k.shot, &k.key),
            Self::Music(k) => of(&k.shot, &k.key),
            Self::Fx(k) => of(&k.shot, &k.key),
            Self::Line(k) => of(&k.shot, &k.key),
            Self::Event(k) => of(&k.shot, &k.key),
        }
    }
}
