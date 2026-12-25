use anyhow::{Result, ensure};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{Error, MapAccess, Visitor, value::MapAccessDeserializer},
};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Blend {
    #[default]
    Normal,
    Add,
    Multiply,
}

#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Facing {
    #[default]
    Upright,
    Camera,
    Fixed,
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SpriteDesc {
    pub image: String,
    pub clip: String,
    pub layer: String,
    pub order: f32,
    pub facing: Facing,
    pub flip: bool,
    pub flop: bool,
    pub size: Option<[f32; 2]>,
    pub repeat: bool,
    pub blend: Blend,
    pub lit: Option<f32>,
    pub glow: f32,
    pub alpha: f32,
    pub outline: Option<[f32; 4]>,
    pub outline_width: f32,
    pub sway: f32,
    pub effect: String,
    pub values: [f32; 4],
}
impl Default for SpriteDesc {
    fn default() -> Self {
        Self {
            image: String::new(),
            clip: String::new(),
            layer: String::new(),
            order: 0.0,
            facing: Facing::Upright,
            flip: false,
            flop: false,
            size: None,
            repeat: false,
            blend: Blend::Normal,
            lit: None,
            glow: 1.0,
            alpha: 1.0,
            outline: None,
            outline_width: 1.0,
            sway: 0.0,
            effect: String::new(),
            values: [0.0; 4],
        }
    }
}
pub fn named<'de, D: Deserializer<'de>>(d: D) -> Result<Option<SpriteDesc>, D::Error> {
    struct Either;
    impl<'de> Visitor<'de> for Either {
        type Value = Option<SpriteDesc>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "the name of a sprite or a table with image = \"…\"")
        }
        fn visit_unit<E: Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_none<E: Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
            d.deserialize_any(self)
        }
        fn visit_str<E: Error>(self, v: &str) -> Result<Self::Value, E> {
            Ok(Some(SpriteDesc { image: v.into(), ..Default::default() }))
        }
        fn visit_map<A: MapAccess<'de>>(self, m: A) -> Result<Self::Value, A::Error> {
            SpriteDesc::deserialize(MapAccessDeserializer::new(m)).map(Some)
        }
    }
    d.deserialize_any(Either)
}
impl SpriteDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(!self.image.is_empty(), "sprite needs image, the name of a file in sprites/");
        ensure!(!self.repeat || self.size.is_some(), "sprite.repeat needs size, the area to fill in metres");
        if let Some(s) = self.size {
            ensure!(s[0] > 0.0 && s[1] > 0.0, "sprite.size has to be larger than 0");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Deserialize)]
    struct T {
        #[serde(deserialize_with = "named")]
        sprite: Option<SpriteDesc>,
    }
    #[test]
    fn a_name_or_a_table() {
        let t = |s: &str| toml::from_str::<T>(s).map(|t| t.sprite.unwrap());
        assert_eq!(t("sprite = 'hero'").unwrap().image, "hero");
        let s = t("sprite = { image = 'hero', flip = true, blend = 'add' }").unwrap();
        assert!(s.flip && s.blend == Blend::Add && s.glow == 1.0);
        assert!(t("sprite = { image = 'hero', flap = 1 }").is_err());
    }
}
