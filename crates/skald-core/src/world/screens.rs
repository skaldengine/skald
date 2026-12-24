//! Schritte des Spiels über das ganze Bild, `[[screen]]`: Skripte blenden sie ein und aus und ändern ihre Werte.
use super::World;
use crate::scene::SceneDesc;
use anyhow::{Context, Result, anyhow, ensure};
use serde_json::{Map, Value, json};
use skald_render::{OwnLook, ScreenAt, ScreenDesc, ScreenView, Shade, Shelf, check_pictures};

struct Screen {
    desc: ScreenDesc,
    /// Anteil am Bild: von, bis, ab wann, wie viele Sekunden
    from: f32,
    to: f32,
    at: f32,
    secs: f32,
}
impl Screen {
    fn new(d: &ScreenDesc) -> Self {
        Self { desc: d.clone(), from: d.strength, to: d.strength, at: 0.0, secs: 0.0 }
    }
    fn now(&self, time: f32) -> f32 {
        if self.secs <= 0.0 {
            return self.to;
        }
        self.from + (self.to - self.from) * ((time - self.at) / self.secs).clamp(0.0, 1.0)
    }
}
#[derive(Default)]
pub struct Screens(Vec<Screen>);

impl Screens {
    pub(super) fn new(s: &SceneDesc) -> Self {
        Self(s.screen.iter().map(Screen::new).collect())
    }
    pub(super) fn fit(&self, shelf: &Shelf) -> Result<()> {
        self.0.iter().map(|s| &s.desc).try_for_each(|d| {
            shelf.fits(d.hook(), &d.shader, &d.values).with_context(|| format!("[[screen]] '{}'", d.key()))
        })?;
        check_pictures(&self.0.iter().map(|s| s.desc.clone()).collect::<Vec<_>>(), shelf).context("[[screen]]")
    }
    /// Alles, was gerade zu sehen ist
    pub(super) fn view(&self, time: f32) -> Vec<ScreenView> {
        let seen = self.0.iter().map(|s| (s, s.now(time))).filter(|s| s.1 > 0.0);
        let mut all: Vec<_> = seen
            .map(|(s, strength)| ScreenView {
                name: s.desc.key().into(),
                look: OwnLook { shader: s.desc.shader.clone(), values: s.desc.values.clone() },
                strength,
                at: s.desc.at,
                picture: s.desc.picture,
                repeat: s.desc.repeat,
                limit: s.desc.limit,
            })
            .collect();
        all.sort_by_key(|s| s.at != ScreenAt::Light);
        all
    }
}

impl World {
    /// Die Szene hat andere bekommen, z. B. im Editor
    pub fn set_screens(&mut self, s: &SceneDesc) -> Result<()> {
        let new = Screens::new(s);
        new.fit(&self.shades.shelf)?;
        self.scene.screen.clone_from(&s.screen);
        self.screens = new;
        Ok(())
    }
    fn screen_at(&self, name: &str) -> Result<usize> {
        self.screens.0.iter().position(|s| s.desc.key() == name).with_context(|| {
            let all: Vec<_> = self.screens.0.iter().map(|s| s.desc.key()).collect();
            let has = if all.is_empty() { "none".into() } else { all.join(", ") };
            anyhow!("the scene '{}' has no [[screen]] called '{name}'. It has: {has}", self.scene_name)
        })
    }
    /// Wie stark er gerade ist
    pub fn screen_strength(&self, name: &str) -> Result<f32> {
        Ok(self.screens.0[self.screen_at(name)?].now(self.clock()))
    }
    /// In so vielen Sekunden auf diese Stärke
    pub fn fade_screen(&mut self, name: &str, to: f32, secs: f32) -> Result<()> {
        ensure!(to.is_finite() && secs.is_finite(), "strength and seconds have to be finite numbers");
        let (k, now) = (self.screen_at(name)?, self.clock());
        let s = &mut self.screens.0[k];
        (s.from, s.to, s.at, s.secs) = (s.now(now), to.clamp(0.0, 1.0), now, secs.max(0.0));
        Ok(())
    }
    /// Genannte Werte ändern sich, leer gibt die der Szene zurück
    pub fn set_screen(&mut self, name: &str, new: Shade) -> Result<()> {
        let k = self.screen_at(name)?;
        let s = &mut self.screens.0[k].desc;
        self.shades.shelf.fits(s.hook(), &s.shader, &new)?;
        if new.is_empty() {
            s.values = self.scene.screen.get(k).map(|d| d.values.clone()).unwrap_or_default();
        }
        s.values.extend(new);
        Ok(())
    }
    /// Für den Spielstand: was Skripte daran geändert haben. Ein Übergang gilt als fertig
    pub(crate) fn note_screens(&self) -> Option<Value> {
        let mut all = Map::new();
        for (s, d) in self.screens.0.iter().zip(&self.scene.screen) {
            if s.to != d.strength || s.desc.values != d.values {
                all.insert(d.key().into(), json!({ "strength": s.to, "values": s.desc.values }));
            }
        }
        (!all.is_empty()).then_some(Value::Object(all))
    }
    /// Was nicht mehr zu dieser Fassung des Spiels passt, fällt weg
    pub(crate) fn put_screens(&mut self, all: &Value) {
        for (name, v) in all.as_object().into_iter().flatten() {
            let to = v.get("strength").and_then(Value::as_f64).unwrap_or(1.0) as f32;
            let values = v.get("values").cloned().unwrap_or_else(|| json!({}));
            let new = serde_json::from_value(values).map_err(anyhow::Error::from);
            let done = new.and_then(|s| self.set_screen(name, s)).and_then(|()| self.fade_screen(name, to, 0.0));
            if let Err(e) = done {
                log::warn!("the saved [[screen]] '{name}' does not fit this version of the game: {e:#}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_screen_fades_by_the_clock_and_costs_nothing_when_it_is_gone() {
        let mut s = Screens(vec![Screen::new(&ScreenDesc { shader: "night".into(), ..Default::default() })]);
        assert_eq!((s.view(5.0)[0].strength, s.view(5.0)[0].at), (1.0, ScreenAt::After));
        let one = &mut s.0[0];
        (one.to, one.at, one.secs) = (0.0, 10.0, 2.0);
        assert_eq!(s.view(11.0)[0].strength, 0.5);
        assert!(s.view(12.0).is_empty());
    }
    #[test]
    fn light_comes_first_the_rest_keeps_its_order() {
        let one = |shader: &str, at| Screen::new(&ScreenDesc { shader: shader.into(), at, ..Default::default() });
        let s = Screens(vec![one("b", ScreenAt::After), one("c", ScreenAt::Solid), one("a", ScreenAt::Light)]);
        let all: Vec<_> = s.view(0.0).into_iter().map(|s| s.look.shader).collect();
        assert_eq!(all, ["a", "b", "c"]);
    }
}
