use super::{World, region};
use crate::weather::Weather;
use glam::Vec3;
use skald_render::{Camera, View};
use std::{collections::HashMap, mem::replace};

impl World {
    pub fn view_from(&mut self, cam: &Camera, mesh: &HashMap<String, u32>, slot: &HashMap<u32, u32>) -> View {
        let weather = self.weather_at(cam.pos).map(|w| replace(&mut self.weather, w));
        let home = replace(&mut self.cam, *cam);
        let view = self.view(mesh, slot);
        self.cam = home;
        if let Some(w) = weather {
            self.weather = w;
        }
        view
    }
    fn weather_at(&self, at: Vec3) -> Option<Weather> {
        let (s, d) = (self.scape.as_ref()?, self.scene.weather.as_ref()?);
        let ruler = s.ruler_at(at);
        if ruler == s.ruler() {
            return None;
        }
        let name = match ruler {
            Some(i) => region::state(&s.country.land.desc.region[i].name),
            None => self.plain_weather()?,
        };
        let mut new = self.weather.clone();
        new.change(&name, d.find(&name).ok()?, 0.0);
        Some(new)
    }
}
