//! `[canvas]` und `[[layer]]`: Was eine Szene zur 2D-Szene macht, wie groß sie zu sehen ist und wie tief sie gestaffelt
//! ist.
use crate::{FollowDesc, LookDesc};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// Wie Bilder auf den Bildschirm kommen
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// In der Auflösung der Bilder gezeichnet und in ganzen Zahlen vergrößert: jeder Punkt bleibt ein Quadrat
    #[default]
    Pixel,
    /// In der Auflösung des Bildschirms, mit geglätteten Bildern
    Smooth,
}
/// Hintergrund: eine Farbe oder ein Verlauf von oben nach unten
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum Back {
    One([f32; 3]),
    Fade(Vec<[f32; 3]>),
}
impl Back {
    /// Vier Farben von oben nach unten
    pub fn four(&self) -> [[f32; 3]; 4] {
        match self {
            Back::One(c) => [*c; 4],
            Back::Fade(v) => std::array::from_fn(|i| {
                let t = i as f32 / 3.0 * v.len().saturating_sub(1) as f32;
                let (a, k) = (t.floor() as usize, t.fract());
                let b = (a + 1).min(v.len().saturating_sub(1));
                std::array::from_fn(|c| v.get(a).map_or(0.0, |x| x[c]) * (1.0 - k) + v.get(b).map_or(0.0, |x| x[c]) * k)
            }),
        }
    }
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct CanvasDesc {
    pub style: Style,
    /// So viele Meter sind vom unteren zum oberen Bildrand zu sehen
    pub height: f32,
    /// Bildpunkte je Meter
    pub texels: f32,
    /// Bildmitte am Anfang
    pub at: [f32; 2],
    pub zoom: f32,
    /// Weiter als bis hier zeigt die Kamera nichts: links, unten, rechts, oben
    pub bounds: Option<[f32; 4]>,
    pub follow: Option<FollowDesc>,
    /// Schwere in m/s², nach unten. 0 für Spiele von oben
    pub gravity: f32,
    pub back: Back,
    /// Licht, das überall ist
    pub ambient: [f32; 3],
    /// Mit `false` leuchten alle Bilder so, wie sie gemalt sind, und Lampen gibt es nicht
    pub lit: bool,
    /// Licht in so vielen Stufen statt fließend, 0 = fließend
    pub light_steps: u32,
    /// Wie weit Licht in feste Dinge eindringt, in Metern
    pub soak: f32,
    /// Wie viel Licht beleuchtete Dinge an ihre Umgebung weitergeben
    pub bounce: f32,
    /// Farbe der Luft, in der hintere Ebenen verschwinden
    pub haze: [f32; 3],
    /// Wie hell Staub und Feuchte in der Luft im Licht der Lampen leuchten
    pub air: f32,
    /// Licht von sehr weit weg: Sonne oder Mond
    pub sun: Option<SunDesc>,
    pub look: LookDesc,
}
impl Default for CanvasDesc {
    fn default() -> Self {
        Self {
            style: Style::Pixel,
            height: 11.25,
            texels: 16.0,
            at: [0.0; 2],
            zoom: 1.0,
            bounds: None,
            follow: None,
            gravity: 30.0,
            back: Back::One([0.01, 0.012, 0.02]),
            ambient: [0.25; 3],
            lit: true,
            light_steps: 0,
            soak: 0.5,
            bounce: 0.6,
            haze: [0.05, 0.07, 0.1],
            air: 0.05,
            sun: None,
            look: LookDesc::default(),
        }
    }
}
impl CanvasDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(self.height > 0.1, "canvas.height is the visible height in metres, it has to be larger than 0.1");
        ensure!(self.texels >= 1.0, "canvas.texels are picture points per metre, at least 1");
        ensure!((0.05..=20.0).contains(&self.zoom), "canvas.zoom goes from 0.05 to 20");
        if let Some([a, b, c, d]) = self.bounds {
            ensure!(c > a && d > b, "canvas.bounds are [left, bottom, right, top], each side has to be larger");
        }
        if let Back::Fade(v) = &self.back {
            ensure!(!v.is_empty(), "canvas.back needs at least one colour");
        }
        self.follow.as_ref().map_or(Ok(()), |f| f.check())?;
        if let Some(s) = &self.sun {
            ensure!(s.dir[0].hypot(s.dir[1]) > 1e-4, "canvas.sun.dir has no length, use for example [0.5, -1]");
        }
        self.look.check()
    }
}

/// `[canvas.sun]`
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SunDesc {
    /// Wohin die Strahlen gehen
    pub dir: [f32; 2],
    /// Wie sehr sie von vorn kommen: 0 streift die Bilder nur, 2 leuchtet sie flach aus
    pub front: f32,
    pub color: [f32; 3],
    pub power: f32,
    /// Weichheit der Schatten in Metern
    pub radius: f32,
    pub shadow: bool,
    /// Strahlen in der Luft
    pub fog: f32,
}
impl Default for SunDesc {
    fn default() -> Self {
        let (dir, color) = ([0.5, -1.0], [1.0, 0.92, 0.78]);
        Self { dir, front: 0.7, color, power: 1.0, radius: 0.3, shadow: true, fog: 1.0 }
    }
}

/// Reihenfolge innerhalb einer Ebene
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    /// Nach `order`, bei Gleichstand nach der Reihenfolge im Text
    #[default]
    Order,
    /// Was weiter unten steht, liegt vorn: für den Blick von schräg oben
    Y,
}
/// `[[layer]]`: hinten zuerst
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LayerDesc {
    pub name: String,
    /// 1 zieht mit der Kamera mit wie die Spielebene, 0 steht still, über 1 liegt davor. Eine Zahl oder zwei
    pub parallax: Parallax,
    pub sort: Sort,
    /// Wie stark Lampen wirken, 0 = so hell wie gemalt
    pub lit: f32,
    /// Anteil der Luftfarbe, 0 bis 1
    pub haze: f32,
    /// Unschärfe in Metern
    pub blur: f32,
    #[serde(deserialize_with = "crate::de::color")]
    pub tint: [f32; 4],
    pub visible: bool,
    /// Zeigt statt eigener Bilder das Spiegelbild dieser Ebene, unter allem, was dort steht
    pub mirror: String,
    /// Höhe des Spiegels in der Welt. Ohne Angabe spiegelt sich jedes Ding an seinem Fußpunkt, für den Blick von oben
    pub mirror_at: Option<f32>,
    /// So weit schwankt das Spiegelbild, in Metern
    pub ripple: f32,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum Parallax {
    One(f32),
    Each([f32; 2]),
}
impl Parallax {
    pub fn both(self) -> [f32; 2] {
        match self {
            Parallax::One(p) => [p; 2],
            Parallax::Each(p) => p,
        }
    }
}
/// Ebene, auf der alles steht, was keine nennt
pub const MAIN: &str = "main";
impl Default for LayerDesc {
    fn default() -> Self {
        Self {
            name: MAIN.into(),
            parallax: Parallax::One(1.0),
            sort: Sort::Order,
            lit: 1.0,
            haze: 0.0,
            blur: 0.0,
            tint: [1.0; 4],
            visible: true,
            mirror: String::new(),
            mirror_at: None,
            ripple: 0.06,
        }
    }
}
impl LayerDesc {
    /// Alle Ebenen einer Szene. `main` kommt vor die erste mit `parallax` über 1, wenn der Text sie nicht nennt
    pub fn complete(mut list: Vec<LayerDesc>) -> Result<Vec<LayerDesc>> {
        for (i, l) in list.iter().enumerate() {
            ensure!(!l.name.is_empty(), "[[layer]] no. {} needs a name", i + 1);
            ensure!(!list[..i].iter().any(|o| o.name == l.name), "there are two layers called '{}'", l.name);
        }
        if !list.iter().any(|l| l.name == MAIN) {
            let at = list.iter().position(|l| l.parallax.both()[0] > 1.0).unwrap_or(list.len());
            list.insert(at, LayerDesc::default());
        }
        ensure!(list.len() <= 64, "there are {} layers, 64 are allowed", list.len());
        for l in list.iter().filter(|l| !l.mirror.is_empty()) {
            let of = list.iter().find(|o| o.name == l.mirror);
            let at = || format!("[[layer]] '{}' mirrors '{}'", l.name, l.mirror);
            ensure!(of.is_some(), "{}, but there is no such layer", at());
            ensure!(of.is_some_and(|o| o.mirror.is_empty()), "{}, which is a mirror itself", at());
        }
        Ok(list)
    }
    pub fn swap(list: &[LayerDesc], at: usize, new: LayerDesc) -> Result<Vec<LayerDesc>> {
        ensure!(new.name == list[at].name, "a layer keeps its name, '{}' cannot become '{}'", list[at].name, new.name);
        let mut all = list.to_vec();
        all[at] = new;
        Self::complete(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn main_layer_lies_before_the_front() {
        let l = |n: &str, p| LayerDesc { name: n.into(), parallax: Parallax::One(p), ..Default::default() };
        let v = LayerDesc::complete(vec![l("sky", 0.1), l("front", 1.4)]).unwrap();
        assert_eq!(v.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["sky", "main", "front"]);
        assert!(LayerDesc::complete(vec![l("a", 1.0), l("a", 1.0)]).is_err());
    }
    #[test]
    fn a_mirror_needs_a_layer_that_is_none() {
        let l = |n: &str, of: &str| LayerDesc { name: n.into(), mirror: of.into(), ..Default::default() };
        assert!(LayerDesc::complete(vec![l("lake", "main")]).is_ok());
        assert!(LayerDesc::complete(vec![l("lake", "sea")]).is_err());
        assert!(LayerDesc::complete(vec![l("lake", "main"), l("ice", "lake")]).is_err());
    }
    #[test]
    fn gradients_have_four_stops() {
        let b = Back::Fade(vec![[0.0; 3], [3.0; 3]]).four();
        assert!((b[1][0] - 1.0).abs() < 1e-5 && b[3][2] == 3.0);
    }
}
