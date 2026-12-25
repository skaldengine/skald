use super::{
    ease::Ease,
    shot::{Focus, Point},
};
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TrackDesc {
    Actor(Of<ActorKey>),
    Light(Of<LightKey>),
    Looks(Of<LooksKey>),
    Camera(Keys<CameraKey>),
    Env(Keys<EnvKey>),
    Time(Keys<TimeKey>),
    Fade(Keys<FadeKey>),
    Sound(Keys<SoundKey>),
    Music(Keys<MusicKey>),
    Fx(Keys<FxKey>),
    Line(Keys<LineKey>),
    Event(Keys<EventKey>),
    Scene(Keys<SceneKey>),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keys<K> {
    pub shot: Option<String>,
    pub restore: Option<bool>,
    pub key: Vec<K>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Of<K> {
    pub who: String,
    pub shot: Option<String>,
    pub restore: Option<bool>,
    pub key: Vec<K>,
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
pub trait At {
    fn t(&self) -> f32;
}
keys! {
    ActorKey {
        pos: Option<[f32; 3]>, jump: Option<bool>, ease: Option<Ease>, yaw: Option<f32>,
        rot: Option<[f32; 3]>, size: Option<f32>,
        clip: Option<String>, start: Option<f32>, speed: Option<f32>, hold: Option<bool>, fade: Option<f32>,
        base: Option<String>,
        gesture: Option<String>,
        look: Option<Point>,
        #[serde(default)]
        reach: BTreeMap<String, Point>,
        mood: Option<String>, strength: Option<f32>,
        #[serde(default)]
        face: BTreeMap<String, f32>,
        say: Option<String>, text: Option<String>,
        visible: Option<bool>,
        on: Option<String>, offset: Option<[f32; 3]>, tilt: Option<[f32; 3]>,
    }
    LightKey {
        ease: Option<Ease>, power: Option<f32>, glow: Option<f32>, color: Option<[f32; 3]>, kelvin: Option<f32>,
        range: Option<f32>, inner: Option<f32>, outer: Option<f32>, radius: Option<f32>, size: Option<[f32; 2]>,
        dir: Option<[f32; 3]>, roll: Option<f32>, fog: Option<f32>, flicker: Option<f32>,
    }
    LooksKey {
        ease: Option<Ease>, snow: Option<f32>, wet: Option<f32>, dirt: Option<f32>, dirt_color: Option<[f32; 3]>,
        dissolve: Option<f32>, tint: Option<[f32; 4]>, glow: Option<f32>, fire: Option<f32>, fire_tint: Option<[f32; 3]>,
    }
    CameraKey {
        ease: Option<Ease>, fov: Option<f32>, lens: Option<f32>, roll: Option<f32>, aperture: Option<f32>,
        focus: Option<Focus>, handheld: Option<f32>, shake: Option<f32>,
        offset: Option<[f32; 3]>,
    }
    TimeKey { ease: Option<Ease>, scale: f32 }
    FadeKey { ease: Option<Ease>, value: f32 }
    SoundKey {
        name: String, at: Option<Point>, vol: Option<f32>, pitch: Option<f32>,
        r#loop: Option<bool>, stop: Option<bool>, fade: Option<f32>,
    }
    MusicKey { name: String, vol: Option<f32>, fade: Option<f32> }
    FxKey {
        name: Option<String>, effect: Option<String>, secs: Option<f32>, at: Option<String>, pos: Option<[f32; 3]>,
        offset: Option<[f32; 3]>, count: Option<u32>, up: Option<f32>, spread: Option<f32>, size: Option<f32>,
    }
    LineKey {
        who: Option<String>, text: String, secs: Option<f32>, voice: Option<String>,
        id: Option<String>,
    }
    EventKey { name: String }
    SceneKey { name: String }
}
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
    pub fn check(&self) -> Result<()> {
        match self {
            Self::Fx(t) => {
                for k in &t.key {
                    ensure!(k.name.is_some() != k.effect.is_some(), "needs either name or effect at {} s", k.t);
                    ensure!(k.at.is_some() || k.pos.is_some(), "needs at or pos at {} s", k.t);
                }
            }
            Self::Camera(t) => {
                for k in &t.key {
                    ensure!(k.lens.is_none() || k.fov.is_none(), "has both lens and fov at {} s, use one", k.t);
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn times(&self) -> (Option<&str>, Vec<f32>) {
        fn of<'a, K: At>(shot: &'a Option<String>, key: &[K]) -> (Option<&'a str>, Vec<f32>) {
            (shot.as_deref(), key.iter().map(At::t).collect())
        }
        match self {
            Self::Actor(k) => of(&k.shot, &k.key),
            Self::Light(k) => of(&k.shot, &k.key),
            Self::Looks(k) => of(&k.shot, &k.key),
            Self::Camera(k) => of(&k.shot, &k.key),
            Self::Scene(k) => of(&k.shot, &k.key),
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
