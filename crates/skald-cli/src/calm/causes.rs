//! Woher die Unruhe kommt: Jede mögliche Ursache wird einzeln abgeschaltet. Was dadurch ruhiger wird, ist ihr Anteil.
use crate::engine::Engine;
use anyhow::{Result, ensure};
use skald_render::{
    Method, Quality, Rays, T_FAR, T_FOAM, T_FRESH, T_JUMP, T_LEAVES, T_LIFT, T_SHINE, T_SPREAD, T_WIND, Upscaling,
    all_savings, savings_of,
};

pub struct Cause {
    pub name: &'static str,
    pub text: &'static str,
    /// Das Bild sieht ohne sie anders aus: Auch das Vergleichsbild muss ohne sie entstehen
    pub both: bool,
    /// Bekommt den Geometriefehler des Vergleichsbilds dazu
    off: fn(&mut Engine, f32),
}
const fn only(name: &'static str, text: &'static str, off: fn(&mut Engine, f32)) -> Cause {
    Cause { name, text, both: false, off }
}
const fn both(name: &'static str, text: &'static str, off: fn(&mut Engine, f32)) -> Cause {
    Cause { name, text, both: true, off }
}
pub const CAUSES: [Cause; 22] = [
    only("shapes", "models as fine as in the reference", |e, lod| e.r.quality.lod = lod),
    only("leaves", "the edge of leaves stands still", |e, _| e.r.tests |= T_LEAVES),
    only("fade", "levels of detail change at once instead of fading", |e, _| e.r.quality.fade = 0.0),
    only("growth", "leaves double at once instead of growing", |e, _| e.r.tests |= T_JUMP),
    only("pictures", "distant trees stay meshes instead of becoming pictures", |e, _| e.r.tests |= T_FAR),
    only("lift", "rays from distant characters start right at their surface", |e, _| e.r.tests |= T_LIFT),
    only("shine", "small curved surfaces stay as glossy as from nearby", |e, _| e.r.tests |= T_SHINE),
    only("kept", "nothing stays on the card, the world for rays is built anew", |e, _| e.r.tests |= T_FRESH),
    only("glass", "every pixel of glass is traced in full", |e, _| e.r.tests |= savings_of("glass")),
    only("savings", "none of the shortcuts of 'perf savings'", |e, _| e.r.tests |= all_savings()),
    only("noise", "four rays per pixel instead of one", |e, _| e.r.quality.samples = 4),
    only("resolution", "drawn at full resolution", |e, _| e.r.quality.scale = 1.0),
    only("upscaler", "FSR instead of Skald's own upscaler", |e, _| e.r.upscaling.name = Method::Fsr.id().into()),
    only("sharpening", "no sharpening", |e, _| e.r.quality.sharpen = 0.0),
    both("indirect", "no indirect light", |e, _| e.r.quality.indirect = Rays::Off),
    both("reflections", "no reflections", |e, _| e.r.quality.reflections = Rays::Off),
    both("fog", "no fog", |e, _| e.r.quality.fog = skald_render::Level::Off),
    both("hair", "no single hairs from `groom`", |e, _| e.r.quality.hair = skald_render::Level::Off),
    both("particles", "no particles, no spray, no smoke", |e, _| {
        (e.r.quality.particles, e.r.quality.weather) = (0.0, 0.0);
        e.r.quality.smoke = skald_render::Level::Off;
    }),
    both("wind", "no wind", |e, _| e.r.tests |= T_WIND),
    both("foam", "water without foam", |e, _| e.r.tests |= T_FOAM),
    both("water_rays", "sun and mirror image on water are not scattered", |e, _| e.r.tests |= T_SPREAD),
];

pub fn pick(names: &[String]) -> Result<Vec<&'static Cause>> {
    let known = || CAUSES.iter().map(|c| c.name).collect::<Vec<_>>().join(", ");
    for n in names {
        ensure!(
            n == "all" || CAUSES.iter().any(|c| c.name == *n),
            "Cause '{n}' does not exist. Available: {}",
            known()
        );
    }
    let asked = |c: &&Cause| names.iter().any(|n| n == "all" || n == c.name);
    Ok(CAUSES.iter().filter(asked).collect())
}

/// Einstellungen des Renderers, die eine Messung ändert
pub struct Before(Quality, Upscaling, u32, u64);
impl Before {
    pub fn of(e: &Engine) -> Self {
        Self(e.r.quality, e.r.upscaling.clone(), e.r.reference, e.r.tests)
    }
    pub fn restore(&self, e: &mut Engine) {
        (e.r.quality, e.r.upscaling, e.r.reference, e.r.tests) = (self.0, self.1.clone(), self.2, self.3);
    }
}
impl Cause {
    pub fn switch_off(&self, e: &mut Engine, lod: f32) {
        (self.off)(e, lod);
    }
}
