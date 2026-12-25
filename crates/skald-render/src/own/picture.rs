//! `picture` an einem `[[screen]]`: Er schreibt nicht auf den Schirm, sondern in ein eigenes Bild, das alle Shader des
//! Spiels lesen können. So entstehen Schritte aus mehreren Durchgängen.
use super::{Given, Kind, ScreenDesc, Shade, Shelf};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use skald_gpu::vk;

/// Längste Kante, und so viele Bilder hat eine Szene höchstens
const EDGE: u32 = 4096;
const MOST: usize = 16;

/// Anteil an dem Bild, das an dieser Stelle auf dem Schirm steht, oder Bildpunkte
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged, expecting = "size is a part of the picture like 0.5, or pixels like [512, 512]")]
pub enum PictureSize {
    Part(f32),
    Pixels([u32; 2]),
}
/// Was ein Bildpunkt fasst
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PictureFormat {
    /// Vier halbgenaue Zahlen, auch über 1 und unter 0
    #[default]
    Light,
    /// Vier Zahlen von 0 bis 1 in 256 Stufen
    Color,
    /// Eine genaue Zahl
    Number,
    /// Vier genaue Zahlen
    Numbers,
}
impl PictureFormat {
    pub(crate) fn vk(self) -> vk::Format {
        match self {
            Self::Light => vk::Format::R16G16B16A16_SFLOAT,
            Self::Color => vk::Format::R8G8B8A8_UNORM,
            Self::Number => vk::Format::R32_SFLOAT,
            Self::Numbers => vk::Format::R32G32B32A32_SFLOAT,
        }
    }
    pub(crate) fn is_wide(self) -> bool {
        matches!(self, Self::Number | Self::Numbers)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PictureDesc {
    pub size: PictureSize,
    pub format: PictureFormat,
}
impl Default for PictureDesc {
    fn default() -> Self {
        Self { size: PictureSize::Part(0.5), format: PictureFormat::Light }
    }
}
impl PictureDesc {
    /// Bildpunkte, wenn an seiner Stelle `whole` auf dem Schirm stehen. `thin`: so oft ist seine Kante halbiert, weil er
    /// zu lange braucht. Eine feste Größe bleibt, wie sie ist: Andere Shader dürfen mit ihr rechnen
    pub(crate) fn pixels(&self, whole: [u32; 2], thin: u32) -> [u32; 2] {
        match self.size {
            PictureSize::Pixels(s) => s,
            PictureSize::Part(p) => whole.map(|n| ((n as f32 * p).round() as u32 >> thin).max(1)),
        }
    }
    pub(crate) fn is_part(&self) -> bool {
        matches!(self.size, PictureSize::Part(_))
    }
    pub(super) fn check(&self, key: &str) -> Result<()> {
        let fine = match self.size {
            PictureSize::Part(p) => p > 0.0 && p <= 1.0,
            PictureSize::Pixels(s) => s.iter().all(|n| (1..=EDGE).contains(n)),
        };
        ensure!(fine, "'{key}': size of its picture is a part from 0 to 1 like 0.5, or pixels like [512, 512]");
        Ok(())
    }
}

/// So heißt ein Bild in [`super::Grids`]. Ein `[[compute]]` kann nicht so heißen
pub(crate) fn row_name(name: &str) -> String {
    format!("[[screen]] {name}")
}
/// Aus welchem Bild dieser Wert liest: das mit seinem Namen, wenn `values` kein anderes nennt
pub(super) fn source<'a>(name: &'a str, given: [Option<&'a Shade>; 3]) -> &'a str {
    let own = given.into_iter().flatten().rev().find_map(|s| match s.get(name) {
        Some(Given::Name(n)) if !n.is_empty() => Some(n.as_str()),
        _ => None,
    });
    own.unwrap_or(name)
}

/// Gibt es jedes Bild, das diese Schritte lesen, und nennt keiner sein eigenes? Hat eine Datei `draw` und `screen`, steht
/// dessen Name trotzdem in beider Werten, dort ist es dann leer
pub fn check_pictures(all: &[ScreenDesc], shelf: &Shelf) -> Result<()> {
    let has = |n: &str| all.iter().any(|d| d.picture.is_some() && d.key() == n);
    ensure!(all.iter().filter(|d| d.picture.is_some()).count() <= MOST, "a scene can have at most {MOST} pictures");
    for d in all {
        let Some((_, s)) = shelf.find(&d.shader) else { continue };
        for v in s.values.iter().filter(|v| v.kind == Kind::Picture) {
            let from = source(&v.name, [Some(&d.values), None, None]);
            ensure!(
                d.picture.is_none() || from != d.key() || !d.values.contains_key(&v.name),
                "'{from}' reads its own picture through the value '{}'. Use p.old(uv) for that",
                v.name
            );
            ensure!(
                has(from),
                "'{}' reads a picture '{from}' that no step writes. Add a [[screen]] with name = \"{from}\" and \
                 picture = {{}}, or name another one in values = {{ {} = \"…\" }}",
                d.key(),
                v.name
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{super::ShaderFile, *};
    fn file(name: &str, text: &str) -> (ShaderFile, String) {
        (
            ShaderFile { name: name.into(), path: name.into(), label: name.into(), text: None, on: crate::On::Both },
            text.into(),
        )
    }
    #[test]
    fn a_picture_is_a_part_of_the_screen_or_has_its_own_size() {
        let d = |t: &str| serde_json::from_str::<PictureDesc>(t).unwrap();
        assert_eq!(d("{}").pixels([1920, 1081], 0), [960, 541]);
        assert_eq!(d(r#"{"size": 0.25}"#).pixels([1920, 1080], 1), [240, 135]);
        assert_eq!(d(r#"{"size": 0.001}"#).pixels([100, 100], 2), [1, 1]);
        assert_eq!(d(r#"{"size": [256, 64], "format": "number"}"#).pixels([1920, 1080], 2), [256, 64]);
        assert!(d(r#"{"size": 1.5}"#).check("a").is_err() && d(r#"{"size": [0, 4]}"#).check("a").is_err());
        assert!(serde_json::from_str::<PictureDesc>(r#"{"keep": true}"#).is_err());
        let e = serde_json::from_str::<PictureDesc>(r#"{"size": "big"}"#).unwrap_err();
        assert!(e.to_string().contains("[512, 512]"));
    }
    #[test]
    fn a_step_writes_into_a_picture_that_others_read() {
        let s = Shelf::read(vec![
            file(
                "blur",
                "struct Values {\n    Picture from;\n};\nfloat4 draw(Pixel p, Values v) { return p.old(p.uv); }\n",
            ),
            file(
                "glow",
                "struct Values {\n    Picture soft; // what glows\n};\nfloat3 screen(Pixel p, Values v) \
                          { return p.color + v.soft.at(p.uv).rgb; }\n",
            ),
            file("flat", "float4 draw(float2 at) { return 0; }\n"),
        ]);
        assert_eq!(s.shaders.len(), 2);
        let o = s.own().unwrap();
        let game = &o.made["own_game.slang"];
        assert!(game.contains("case 1: return own::s_blur::draw(p") && game.contains("v.soft.size = int2("));
        assert!(o.made["own_check.slang"].contains("own_draw_of"));
        let all = |t: &str| -> Result<()> {
            let d = serde_json::from_str::<Vec<ScreenDesc>>(t)?;
            ScreenDesc::check_all(&d)?;
            d.iter().try_for_each(|d| s.fits(d.hook(), &d.shader, &d.values))?;
            check_pictures(&d, &s)
        };
        let why = |t: &str| all(t).unwrap_err().to_string();
        all(r#"[{"shader": "blur", "name": "soft", "at": "before", "picture": {"size": 0.25}, "repeat": 4,
                "limit": 0.5, "values": {"from": "other"}},
                {"shader": "blur", "name": "other", "picture": {}, "values": {"from": "soft"}},
                {"shader": "glow", "at": "before"}]"#)
        .unwrap();
        assert!(why(r#"[{"shader": "glow"}]"#).contains("name = \"soft\""));
        assert!(why(r#"[{"shader": "glow", "picture": {}}]"#).contains("float4 draw"));
        assert!(
            why(r#"[{"shader": "blur", "name": "a", "picture": {}, "values": {"from": "a"}}]"#).contains("p.old(uv)")
        );
        assert!(why(r#"[{"shader": "blur", "at": "light", "picture": {}}]"#).contains("light"));
        assert!(why(r#"[{"shader": "glow", "repeat": 0}]"#).contains("1 to 32"));
    }
}
