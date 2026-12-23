//! Geteilter Bildschirm: Jede Kamera kann in einem anderen Wetter stehen, weil jede in einer anderen Gegend des Landes
//! sein kann. Das der ersten ist das der Welt: Danach richten sich Wind, Straße und Skripte. Die übrigen haben nur eines
//! für sich, sobald es sich unterscheidet, vorher kosten sie nichts. Gewitter und Boden der Szene teilen sich alle.
use super::{Lage, Weather, WeatherDesc, storm::Storm};
use crate::world::{MOST, World};
use anyhow::Result;

impl Weather {
    /// Was die Kamera `k` sieht
    pub fn of(&self, k: usize) -> &Weather {
        k.checked_sub(1).and_then(|k| self.views.get(k)).unwrap_or(self)
    }
    /// So viele Kameras haben ihr eigenes, die erste mitgezählt
    pub(crate) fn apart(&self) -> usize {
        self.views.len() + 1
    }
    /// Die ersten `n` Kameras bekommen ihr eigenes Wetter. Es beginnt als das der Welt
    pub(crate) fn part(&mut self, n: usize) {
        while self.views.len() + 1 < n.min(MOST) {
            let own = Self { views: vec![], soil: None, storm: Storm::default(), ..self.clone() };
            self.views.push(own);
        }
    }
    /// Neues Wetter nur für eine Kamera. Vorher braucht sie ein eigenes, siehe [`Self::part`]
    pub(crate) fn change_of(&mut self, k: usize, name: &str, to: Lage, seconds: f32) {
        match k.checked_sub(1) {
            Some(k) => self.views.get_mut(k).into_iter().for_each(|v| v.change(name, to, seconds)),
            None => self.change(name, to, seconds),
        }
    }
    /// Neues Wetter überall
    pub(super) fn change_all(&mut self, name: &str, to: Lage, seconds: f32) {
        self.views.iter_mut().for_each(|v| v.change(name, to, seconds));
        self.change(name, to, seconds);
    }
    /// Boden überall gleich setzen
    pub(crate) fn ground_all(&mut self, set: impl Fn(&mut Weather)) {
        self.views.iter_mut().for_each(&set);
        set(self);
    }
    /// Die Wetter der übrigen Kameras ein Bild weiter
    pub(super) fn step_views(&mut self, w: &World, d: &WeatherDesc, dt: f32) {
        self.views.truncate(w.panes.count() - 1);
        for v in &mut self.views {
            v.step_mix(dt);
            v.blow(w, dt);
            v.settle(w, d, dt);
        }
    }
    /// Wo es am meisten blitzt: Kamera und Blitze je Minute
    pub(super) fn wildest(&self) -> (usize, f32) {
        let all = self.views.iter().enumerate().map(|(k, v)| (k + 1, v.now.lightning));
        all.fold((0, self.now.lightning), |a, b| if b.1 > a.1 { b } else { a })
    }
}
impl World {
    /// Wetter des Bildes, durch das gerade gesehen wird
    pub(crate) fn weather_here(&self) -> &Weather {
        self.weather.of(self.panes.now)
    }
    pub(crate) fn set_weather_of(&mut self, k: usize, name: &str, seconds: f32) -> Result<()> {
        let to = self.weather_desc()?.find(name)?;
        self.weather.change_of(k, name, to, seconds);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_second_camera_has_its_own_rain() {
        let mut w = Weather::default();
        let rain = Lage { rain: 0.7, lightning: 3.0, ..Lage::default() };
        w.part(2);
        w.change_of(1, "rain", rain, 0.0);
        assert_eq!((w.of(0).now.rain, w.of(1).now.rain, w.of(2).now.rain), (0.0, 0.7, 0.0));
        assert_eq!(w.wildest(), (1, 3.0));
        w.change_all("rain", rain, 0.0);
        assert_eq!((w.of(0).now.rain, w.wildest()), (0.7, (0, 3.0)));
        w.ground_all(|g| g.wet = 0.5);
        assert_eq!((w.of(0).wet, w.of(1).wet), (0.5, 0.5));
    }
}
