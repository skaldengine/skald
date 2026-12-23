//! Was der Renderer von Himmel und Wetter erfährt, und wie sich `[env]` dadurch ändert.
use super::{SkyDesc, Weather, WeatherDesc, astro, dawn, light, wind};
use crate::world::{MOST, World};
use glam::Vec2;
use skald_render::{AIR_CLOUDS, AIR_SKY, AIR_WEATHER, AirGpu, AirView, Env};
use skald_scene::weather::smooth;

/// Halbe Breite der Front in Metern
const FRONT: f32 = 2600.0;
/// So viele Meter eilt die Spitze einer Wolke je m/s Wind voraus
const LEAN: f32 = 45.0;

impl World {
    /// Stimmung und Luft dieses Bildes
    pub(crate) fn air(&self) -> (Env, AirView) {
        let (mut env, mut a) = (self.env(), AirGpu::default());
        let wind = self.wind();
        (a.wind, a.drift) = ([wind.x, wind.z], self.weather.drift.into());
        if let Some(s) = &self.scene.sky {
            self.fill_sky(s, &mut env, &mut a);
        }
        let Some(d) = &self.scene.weather else { return (env, AirView { gpu: a, ..Default::default() }) };
        self.weather_here().fill(d, self, &mut env, &mut a);
        let soil = self.weather.soil.clone().filter(|_| a.pool > 0.0);
        (env, AirView { gpu: a, shelter: true, soil })
    }

    fn fill_sky(&self, s: &SkyDesc, env: &mut Env, a: &mut AirGpu) {
        a.on |= AIR_SKY;
        // `env.sky` über 1 hellt nur die Schatten auf, darunter geht auch die Sonne mit
        let open = env.sky.clamp(0.0, 1.0);
        a.haze = s.haze * if self.scene.weather.is_some() { self.weather_here().now.haze } else { 1.0 };
        let b = astro::bodies(s);
        let k = light::key(s, &b, a.haze, self.cam.pos.y);
        (a.sun_dir, a.moon_dir, a.moon_age) = (b.sun.into(), b.moon.into(), b.age);
        (a.sun_light, a.moon_light, a.key_light) = (k.sun_light.into(), k.moon_light.into(), (k.outside * open).into());
        a.key_y = k.y;
        [a.star_x, a.star_y, a.star_z] = b.stars.map(Into::into);
        (a.ozone, a.altitude, a.night) = (s.ozone, s.altitude, k.night);
        // Sterne erscheinen, sobald der Himmel dunkel genug ist. Vollmond überstrahlt die schwachen
        a.stars = s.stars * k.night.powi(2) * (1.0 - 0.45 * k.ground.length().min(1.0));
        a.glow = 0.03 * k.night;
        a.moon_size = (s.moon_size * 0.5).to_radians();
        env.sun_angle = k.dir.z.atan2(k.dir.x).to_degrees();
        env.sun_height = k.dir.y.asin().to_degrees();
        (env.sun_color, env.sun_strength) = ((k.ground * open).into(), 1.0);
        (env.moon, env.sun_size, env.aurora, env.clouds) = (k.moon, s.sun_size, 0.0, 0.0);
        env.sky_image.clear();
        env.exposure *= 1.0 + (k.eye - 1.0) * open;
    }
}

impl Weather {
    fn fill(&self, d: &WeatherDesc, w: &World, env: &mut Env, a: &mut AirGpu) {
        let n = &self.now;
        a.on |= AIR_WEATHER | AIR_CLOUDS;
        (a.cloud_a, a.cloud_b) = (self.from.clouds_gpu(), self.to.clouds_gpu());
        // Die Front zieht mit dem Wind über die Kamera, zur Halbzeit steht sie genau hier
        let cam = Vec2::new(w.cam.pos.x, w.cam.pos.z) - self.origin;
        let way = (self.mix * 2.0 - 1.0) * if self.mix < 0.5 { 15_000.0 } else { 26_000.0 };
        (a.front, a.front_width) = ([self.dir.x, self.dir.y, cam.dot(self.dir) + way], FRONT);
        (a.cloud_low, a.cloud_high) = (d.cloud_base, d.top());
        (a.cloud_drift, a.cloud_move) = (self.cloud_drift.into(), self.cloud_move.into());
        a.cloud_lean = (self.dir * n.wind * LEAN).into();
        (a.bank_y, a.bank_h, a.bank) = (d.bank_level, d.bank_height.max(1.0), self.bank(d, w.scene.sky.as_ref()));
        // Dach über der Linse und Blitze kennt nur das Wetter der Welt
        a.lens = w.weather.lens[w.panes.now.min(MOST - 1)] * d.lens;
        a.gust = (self.wind.length() / 9.0).min(1.6) * n.gust;
        (a.flash_pos, a.flash, a.flash_color) = w.weather.flash();
        let below = d.below(w.cam.pos.y);
        a.lens *= below;
        [a.rain, a.snow, a.hail, a.sand] = [n.rain, n.snow, n.hail, n.sand].map(|v| v * below);
        (a.wet, a.pool, a.snow_depth) = (self.wet, self.puddles, self.snow_depth);
        (a.drip, a.melt) = (self.drip, self.melt);
        a.snow_line = d.snow_line.unwrap_or(1e6);
        a.autumn = d.autumn.unwrap_or_else(|| w.scene.sky.as_ref().map_or(0.0, autumn));
        (a.wind, a.drift) = (self.wind.into(), self.drift.into());
        (a.rain_dir, a.rain_speed) = (self.rain_dir().into(), wind::RAIN);
        (a.rain_path, a.snow_path, a.sand_color) = (self.rain_path.into(), self.snow_path.into(), d.sand_color);
        // Pflanzen biegen sich nicht beliebig weit. Was ein Skript über 1 hinaus bläst, kommt dazu
        env.wind = 2.8 * (1.0 - (-self.wind.length() / 5.2).exp()) + (env.wind - 1.0).max(0.0);
        // `sky = 0` heißt: von hier ist kein Himmel zu sehen, etwa tief in einem Gang. Dann ändert er auch nichts
        let open = if w.scene.sky.is_some() { env.sky.clamp(0.0, 1.0) } else { 1.0 };
        env.fog += n.fog * below * open;
        env.clouds = 0.0;
        // Unter dichten Wolken öffnet sich das Auge
        let dark = smooth(0.55, 0.95, n.clouds) * n.density.min(1.2) * below;
        env.exposure *= 1.0 + 0.42 * dark * open;
        // Tiefe Sonne im Nebel blendet
        let milk = (a.bank * 26.0 + n.fog * 60.0).min(1.0) * below * (1.0 - dark).max(0.0);
        let sun = if a.on & AIR_SKY != 0 { a.sun_dir[1].asin().to_degrees() } else { env.sun_height };
        let low = smooth(-3.0, 3.0, sun) * smooth(38.0, 14.0, sun);
        env.exposure *= if env.moon { 1.0 } else { 1.0 - 0.45 * milk * low * open };
        a.bow = d.rainbow * self.bow(env);
    }
    /// Dichte der Nebelbank samt dem, was sich morgens von selbst sammelt
    pub(super) fn bank(&self, d: &WeatherDesc, sky: Option<&SkyDesc>) -> f32 {
        let own = sky.filter(|_| d.morning_mist > 0.0).map(|s| dawn::mist(s, self.now.wind, self.now.clouds));
        self.now.bank.max(d.morning_mist * own.unwrap_or(0.0))
    }
    /// Regenbogen: gegenüber hängt noch Regen, während die tiefe Sonne schon wieder durchkommt
    fn bow(&self, env: &Env) -> f32 {
        if env.moon || !(0.5..42.0).contains(&env.sun_height) {
            return 0.0;
        }
        let sun = (1.15 - self.now.clouds * 1.25).clamp(0.0, 1.0);
        (self.veil * 1.6).min(1.0) * sun * ((42.0 - env.sun_height) / 12.0).min(1.0)
    }
    /// Schnee auf Dingen, 0 bis 1 wie `snow_cover`
    pub fn cover(&self) -> f32 {
        (self.snow_depth / 0.05).min(1.0).powf(0.6) * 0.95
    }
}
/// Laubfärbung nach dem Tag im Jahr, auf der Südhalbkugel ein halbes Jahr versetzt
fn autumn(s: &SkyDesc) -> f32 {
    let day = if s.latitude < 0.0 { (s.day + 182.0) % 365.0 } else { s.day };
    let day = day + s.time / 24.0;
    // Das alte Laub verschwindet im März nach und nach unter dem neuen, nicht in einer Nacht
    ((day - 250.0) / 55.0).max((78.0 - day) / 18.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leaves_change_day_by_day() {
        for latitude in [47.0, -35.0] {
            let at = |h: i32| {
                let (day, time) = ((h / 24 % 365 + 1) as f32, (h % 24) as f32);
                autumn(&SkyDesc { day, time, latitude, ..SkyDesc::default() })
            };
            assert!((0..365 * 24).all(|h| (at(h + 1) - at(h)).abs() < 0.01));
        }
        let north = |day: f32| autumn(&SkyDesc { day, time: 0.0, ..SkyDesc::default() });
        assert_eq!((north(20.0), north(80.0), north(172.0), north(320.0)), (1.0, 0.0, 0.0, 1.0));
    }
}
