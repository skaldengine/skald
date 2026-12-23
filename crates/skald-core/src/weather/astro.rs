//! Wo Sonne, Mond und Sterne stehen: Kugeltrigonometrie mit mittleren Bahnen, auf etwa ein Grad genau.
use super::SkyDesc;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// Neigung der Erdachse
const TILT: f32 = 0.4091;
/// Tage eines Jahres und eines Mondmonats. Eine Szene kennt keine Jahreszahl: Nach dem 365. Tag kommt der erste, und
/// dann muss alles wieder stehen wie zuvor. Darum zwölf ganze Monde, jeder knapp einen Tag länger als in Wirklichkeit
const YEAR: f32 = 365.0;
const MONTH: f32 = YEAR / 12.0;

/// Richtungen in der Welt
pub struct Bodies {
    pub sun: Vec3,
    pub moon: Vec3,
    /// 0 Neumond, 0.5 Vollmond
    pub age: f32,
    /// Achsen des Sternenhimmels: Frühlingspunkt, 90° weiter, Himmelspol
    pub stars: [Vec3; 3],
}

/// Ort auf der Erde: Osten und Norden in der Welt, Breite
struct Place {
    east: Vec3,
    north: Vec3,
    lat: f32,
}
impl Place {
    fn of(s: &SkyDesc) -> Self {
        let a = s.north.to_radians();
        let north = Vec3::new(a.cos(), 0.0, a.sin());
        // Blick nach Norden, Osten liegt rechts: bei Norden = −z also +x
        Self { east: Vec3::new(-north.z, 0.0, north.x), north, lat: s.latitude.clamp(-89.0, 89.0).to_radians() }
    }
    /// Stundenwinkel und Deklination zur Richtung
    fn to(&self, hour: f32, dec: f32) -> Vec3 {
        let ((sl, cl), (sd, cd)) = (self.lat.sin_cos(), dec.sin_cos());
        let (up, north) = (sl * sd + cl * cd * hour.cos(), cl * sd - sl * cd * hour.cos());
        let to = self.east * (-cd * hour.sin()) + self.north * north + Vec3::Y * up;
        // Im Zenit rundet sich `y` sonst über 1, und von der Höhe bliebe keine Zahl
        to.normalize().clamp(Vec3::NEG_ONE, Vec3::ONE)
    }
}
/// Rektaszension und Deklination eines Orts an der Ekliptik: Länge und Abstand davon
fn equator(long: f32, off: f32) -> (f32, f32) {
    let dec = (off.sin() * TILT.cos() + off.cos() * TILT.sin() * long.sin()).asin();
    ((long.sin() * TILT.cos() - off.tan() * TILT.sin()).atan2(long.cos()), dec)
}

pub fn bodies(s: &SkyDesc) -> Bodies {
    let here = Place::of(s);
    let days = s.day + s.time / 24.0;
    // Frühlingsanfang am 80. Tag
    let long = (days - 80.0) / YEAR * TAU;
    let (ra, dec) = equator(long, 0.0);
    let hour = (s.time - 12.0) / 24.0 * TAU;
    let age = s.moon_phase.unwrap_or((days - 6.0) / MONTH).rem_euclid(1.0);
    // Der Mond steht um seine Phase weiter östlich, seine Bahn ist um 5° geneigt
    let lunar = long + age * TAU;
    let (mra, mdec) = equator(lunar, 0.089 * lunar.sin());
    let at = |a: f32, d: f32| here.to(hour + ra - a, d);
    Bodies {
        sun: here.to(hour, dec),
        moon: at(mra, mdec),
        age,
        stars: [at(0.0, 0.0), at(PI * 0.5, 0.0), at(0.0, PI * 0.5)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sky(time: f32, day: f32) -> SkyDesc {
        SkyDesc { time, day, moon_phase: Some(0.5), ..Default::default() }
    }
    #[test]
    fn sun_rises_in_the_east_and_culminates_in_the_south() {
        let noon = bodies(&sky(12.0, 172.0)).sun;
        // 90 − 47 + 23.4 Grad hoch, im Süden (+z)
        assert!((noon.y.asin().to_degrees() - 66.4).abs() < 0.6 && noon.z > 0.3 && noon.x.abs() < 0.01, "{noon}");
        let morning = bodies(&sky(6.0, 80.0)).sun;
        assert!(morning.x > 0.99 && morning.y.abs() < 0.02, "{morning}");
        assert!(bodies(&sky(0.0, 172.0)).sun.y < -0.2);
    }
    #[test]
    fn full_moon_stands_opposite_the_sun() {
        let b = bodies(&sky(0.0, 355.0));
        assert!(b.moon.dot(b.sun) < -0.98 && b.moon.y > 0.7, "{} {}", b.moon, b.sun);
    }
    /// In den Tropen steht die Sonne mittags senkrecht: auch dort hat sie eine Höhe
    #[test]
    fn the_zenith_has_a_height() {
        for i in 0..4000 {
            let k = i as f32 / 4000.0;
            let s = SkyDesc { latitude: -23.0 + 46.0 * k, ..sky(11.99 + 0.02 * (k * 37.0).fract(), 365.0 * k) };
            let b = bodies(&s);
            assert!(b.sun.y.asin().is_finite() && b.moon.y.asin().is_finite(), "{} {}", b.sun, b.moon);
        }
    }
    #[test]
    fn nothing_jumps_at_new_year() {
        let at = |day: f32, time: f32| bodies(&SkyDesc { day, time, ..SkyDesc::default() });
        let (old, new) = (at(365.0, 23.99), at(1.0, 0.0));
        assert!(old.sun.distance(new.sun) < 0.01 && old.moon.distance(new.moon) < 0.01, "{} {}", old.moon, new.moon);
        assert!((old.age - new.age).abs() < 0.001 && old.stars[0].distance(new.stars[0]) < 0.01);
    }
    #[test]
    fn the_pole_star_stays() {
        let (a, b) = (bodies(&sky(1.0, 10.0)).stars[2], bodies(&sky(15.0, 200.0)).stars[2]);
        assert!(a.distance(b) < 1e-3 && (a.y.asin().to_degrees() - 47.0).abs() < 0.1 && a.z < 0.0, "{a} {b}");
    }
}
