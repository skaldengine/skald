use super::Settings;
use glam::Vec2;
use skald_render::{Hdr, Level, Look, Quality, Rays, Upscaling, Vision};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volumes {
    pub master: f32,
    pub music: f32,
    pub effects: f32,
    pub ambience: f32,
    pub voice: f32,
    pub interface: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deadzone {
    pub inner: f32,
    pub power: f32,
}
impl Deadzone {
    pub fn apply(&self, v: Vec2) -> Vec2 {
        let l = v.length();
        if l <= self.inner { Vec2::ZERO } else { v / l * ((l - self.inner) / (0.96 - self.inner)).min(1.0) }
    }
    pub fn curve(&self, v: Vec2) -> Vec2 {
        v * v.length().max(1e-6).powf(self.power - 1.0)
    }
}

impl Settings {
    fn share(&self, key: &str) -> f32 {
        self.get(key).num() / 100.0
    }
    pub fn quality(&self) -> Quality {
        let from = |key: &str| Quality::preset(self.get(key).text()).unwrap_or_default();
        let (s, i, r) = (from("graphics.shadows"), from("graphics.indirect"), from("graphics.reflections"));
        let mirror = self.get("graphics.reflections").on();
        Quality {
            shadows: s.shadows,
            hit_shadows: s.hit_shadows,
            gi: self.get("graphics.indirect").on(),
            indirect: i.indirect,
            indirect_reach: i.indirect_reach,
            denoise: i.denoise,
            samples: i.samples,
            bounces: i.bounces,
            reflections: if mirror { r.reflections } else { Rays::Off },
            reflection_reach: r.reflection_reach,
            reflection_rough: r.reflection_rough,
            fog: from("graphics.fog").fog,
            water: from("graphics.water").water,
            smoke: if self.get("graphics.smoke").on() { from("graphics.smoke").smoke } else { Level::Off },
            hair: if self.get("graphics.hair").on() { from("graphics.hair").hair } else { Level::Off },
            weather: from("graphics.weather").weather,
            lod: from("graphics.geometry").lod,
            textures: from("graphics.textures").textures,
            memory: self.share("graphics.texture_memory"),
            particles: from("graphics.particles").particles,
            plants: from("graphics.plants").plants,
            grass: from("graphics.plants").grass,
            effects: from("graphics.effects").effects,
            ..Quality::preset(self.base()).unwrap_or_default()
        }
    }
    pub fn upscaling(&self) -> (Upscaling, Option<f32>) {
        let t = |k: &str| self.get(k).text().to_string();
        let mode = t("graphics.upscale_mode");
        let own = (mode == "custom").then(|| self.share("graphics.resolution"));
        let frames = t("graphics.frame_generation").parse().unwrap_or(0);
        (Upscaling { name: t("graphics.upscaler"), mode, frames }, own)
    }
    pub fn look(&self, plain: bool) -> Look {
        let get = |k: &str| match self.catalog.get(k).and_then(|o| o.plain.clone()) {
            Some(p) if plain && !self.chosen(k) => p,
            _ => self.get(k),
        };
        let share = |k: &str| get(k).num() / 100.0;
        Look {
            motion_blur: share("picture.motion_blur"),
            depth_of_field: get("picture.depth_of_field").on(),
            bloom: share("picture.bloom"),
            grain: share("picture.grain"),
            aberration: share("picture.aberration"),
            vignette: share("picture.vignette"),
            sharpness: share("picture.sharpness"),
            brightness: share("picture.brightness"),
            gamma: get("picture.gamma").num(),
            vision: match get("access.colour_vision").text() {
                "protan" => Vision::Protan,
                "deutan" => Vision::Deutan,
                "tritan" => Vision::Tritan,
                _ => Vision::Off,
            },
            vision_strength: share("access.colour_strength"),
            hdr: Hdr {
                on: get("picture.hdr").on(),
                peak: get("picture.hdr_peak").num(),
                paper: get("picture.hdr_paper").num(),
            },
        }
    }
    pub fn volumes(&self) -> Volumes {
        let v = |k: &str| self.share(k).powf(1.7);
        Volumes {
            master: v("sound.master"),
            music: v("sound.music"),
            effects: v("sound.effects"),
            ambience: v("sound.ambience"),
            voice: v("sound.voice"),
            interface: v("sound.interface"),
        }
    }
    pub fn sticks(&self) -> [Deadzone; 2] {
        let power = match self.get("controls.pad_curve").text() {
            "linear" => 1.0,
            "fine" => 3.0,
            _ => 2.0,
        };
        ["controls.deadzone_left", "controls.deadzone_right"].map(|k| Deadzone { inner: self.share(k), power })
    }
    pub fn look_speed(&self) -> (Vec2, Vec2) {
        let l = self.actions.look;
        let sign = |k: &str| if self.get(k).on() { -1.0 } else { 1.0 };
        let mouse = l.mouse * self.share("controls.mouse_speed");
        let pad = [self.share("controls.pad_speed_x"), self.share("controls.pad_speed_y")];
        (
            Vec2::new(mouse, mouse * sign("controls.mouse_invert")),
            Vec2::new(l.pad[0] * pad[0], l.pad[1] * pad[1] * sign("controls.pad_invert")),
        )
    }
    pub fn shake(&self) -> f32 {
        self.share("access.camera_shake")
    }
    pub fn fov(&self) -> f32 {
        self.get("picture.fov").num()
    }
}
