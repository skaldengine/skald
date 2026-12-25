//! Was eine Karte können darf, aber nicht muss: eine Tabelle mit Name, Voraussetzung und Ersatz.
//! Jeder Weg lässt sich zum Prüfen abschalten, vor dem Start mit SKALD_WITHOUT=name,name oder im laufenden Spiel
//! mit `skald set feature.<name>`. SKALD_WITH schaltet ein, was von selbst aus bliebe.
use super::card::Card;
use ash::{ext, khr, nv, vk};
use std::{
    ffi::CStr,
    sync::atomic::{AtomicBool, Ordering::Relaxed},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Extra {
    MemoryBudget,
    RayPipeline,
    Reorder,
    OpacityMicromap,
    PositionFetch,
    AsyncCompute,
    AsyncLoading,
    World,
}
use Extra::*;
use Usual::*;

/// Eine Zeile der Tabelle
pub struct ExtraInfo {
    pub id: Extra,
    /// Name für Befehle und SKALD_WITHOUT
    pub name: &'static str,
    /// Was die Karte dafür haben muss
    pub needs: &'static str,
    /// Wozu Skald es benutzt
    pub used: &'static str,
    /// Was sonst geschieht
    pub otherwise: &'static str,
    pub state: Usual,
}
/// Was ohne besonderen Wunsch gilt
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usual {
    /// Wird benutzt, wo es geht
    On,
    /// Fertig, aber auf der einzigen Karte zum Prüfen langsamer. Nur mit SKALD_WITH
    Off,
    /// Wird erkannt, aber noch von keinem Schritt benutzt
    Planned,
}
const fn row(
    id: Extra,
    name: &'static str,
    needs: &'static str,
    used: &'static str,
    otherwise: &'static str,
    state: Usual,
) -> ExtraInfo {
    ExtraInfo { id, name, needs, used, otherwise, state }
}
/// Reihenfolge wie in [`Extra`]
pub const EXTRAS: [ExtraInfo; 8] = [
    row(
        MemoryBudget,
        "memory_budget",
        "VK_EXT_memory_budget",
        "knowing how much graphics memory is left",
        "own bookkeeping",
        On,
    ),
    row(
        RayPipeline,
        "ray_pipeline",
        "VK_KHR_ray_tracing_pipeline",
        "indirect light and reflections with a shader per hit",
        "ray queries in a compute shader",
        Off,
    ),
    row(
        Reorder,
        "reorder",
        "ray_pipeline and VK_EXT_ray_tracing_invocation_reorder (or the NV version)",
        "sorting rays by what they hit",
        "the order the driver chooses",
        Planned,
    ),
    row(
        OpacityMicromap,
        "opacity_micromap",
        "VK_EXT_opacity_micromap",
        "rays through leaves without looking into the texture",
        "a texture lookup per leaf",
        Planned,
    ),
    row(
        PositionFetch,
        "position_fetch",
        "VK_KHR_ray_tracing_position_fetch",
        "corners of the triangle a ray hit",
        "the vertex buffer",
        Planned,
    ),
    row(
        AsyncCompute,
        "async_compute",
        "a second queue family that can compute",
        "ray tracing structures and fog beside drawing",
        "one pass after the other",
        Off,
    ),
    row(
        AsyncLoading,
        "async_loading",
        "a second queue family that can compute",
        "copying models and textures to the card beside drawing",
        "copying between the frames, on the same queue",
        On,
    ),
    row(
        World,
        "world",
        "VK_EXT_mesh_shader, VK_KHR_ray_query and VK_KHR_acceleration_structure",
        "every 3D scene",
        "only 2D scenes run",
        On,
    ),
];

/// Was die gewählte Karte davon hat und was gerade benutzt wird
#[derive(Default)]
pub struct Extras {
    /// Das steht im Treiber
    can: [bool; EXTRAS.len()],
    /// Das ist eingerichtet
    has: [bool; EXTRAS.len()],
    on: [AtomicBool; EXTRAS.len()],
}
impl Extras {
    /// Die Karte befragen. Abgeschaltetes wird gar nicht erst eingerichtet.
    pub(super) fn find(instance: &ash::Instance, card: &Card) -> Self {
        let mut rp = vk::PhysicalDeviceRayTracingPipelineFeaturesKHR::default();
        let mut pf = vk::PhysicalDeviceRayTracingPositionFetchFeaturesKHR::default();
        let mut om = vk::PhysicalDeviceOpacityMicromapFeaturesEXT::default();
        let mut f = vk::PhysicalDeviceFeatures2::default();
        // Nur fragen, was die Karte kennt
        let has = |n: &CStr| card.exts.iter().any(|e| e.as_c_str() == n);
        if has(khr::ray_tracing_pipeline::NAME) {
            f = f.push_next(&mut rp);
        }
        if has(khr::ray_tracing_position_fetch::NAME) {
            f = f.push_next(&mut pf);
        }
        if has(ext::opacity_micromap::NAME) {
            f = f.push_next(&mut om);
        }
        unsafe { instance.get_physical_device_features2(card.phys, &mut f) };
        let rays = rp.ray_tracing_pipeline != 0 && card.lacks.is_empty();
        let (with, without) = (listed("SKALD_WITH"), listed("SKALD_WITHOUT"));
        let mut e = Self::default();
        for (id, yes) in [
            (MemoryBudget, has(ext::memory_budget::NAME)),
            (RayPipeline, rays),
            (Reorder, rays && (has(REORDER) || has(nv::ray_tracing_invocation_reorder::NAME))),
            (OpacityMicromap, om.micromap != 0),
            (PositionFetch, pf.ray_tracing_position_fetch != 0),
            (AsyncCompute, card.side.is_some()),
            (AsyncLoading, card.side.is_some()),
            (World, card.lacks.is_empty()),
        ] {
            let x = &EXTRAS[id as usize];
            let named = |l: &[String]| l.iter().any(|n| n == x.name);
            let wanted = x.state != Off || named(&with);
            e.can[id as usize] = yes;
            // Nebenher rechnen kostet nichts, solange es niemand tut. Es bleibt also im laufenden Spiel schaltbar
            e.has[id as usize] = yes && (wanted || id == AsyncCompute) && !named(&without);
            e.on[id as usize].store(e.has[id as usize] && wanted, Relaxed);
        }
        e
    }
    /// Kann die Karte es, auch wenn es niemand eingerichtet hat?
    pub fn can(&self, x: Extra) -> bool {
        self.can[x as usize]
    }
    /// Kann die Karte es und ist es eingerichtet, unabhängig vom Schalter?
    pub fn has(&self, x: Extra) -> bool {
        self.has[x as usize]
    }
    /// Jetzt benutzen?
    pub fn on(&self, x: Extra) -> bool {
        self.on[x as usize].load(Relaxed)
    }
    /// Wird die zweite Warteschlange gebraucht?
    pub(super) fn side(&self) -> bool {
        self.has(AsyncCompute) || self.has(AsyncLoading)
    }
    /// Ein- oder ausschalten. Was die Karte nicht hat, bleibt aus.
    pub fn switch(&self, x: Extra, on: bool) {
        self.on[x as usize].store(on && self.has(x), Relaxed);
    }
}
/// Was die beste Karte hier kann, ohne sie einzurichten
pub fn survey_extras() -> anyhow::Result<Extras> {
    let (_entry, instance, _) = super::instance::open(super::instance::load()?, None, false, &[])?;
    let e = Card::best(&instance).map(|c| Extras::find(&instance, &c));
    unsafe { instance.destroy_instance(None) };
    e
}
/// Steht noch nicht in `ash`
pub(super) const REORDER: &CStr = c"VK_EXT_ray_tracing_invocation_reorder";

fn listed(var: &str) -> Vec<String> {
    let text = std::env::var(var).unwrap_or_default();
    let all: Vec<String> = text.split(',').map(|n| n.trim().into()).filter(|n: &String| !n.is_empty()).collect();
    for n in all.iter().filter(|n| extra(n).is_none()) {
        let names: Vec<_> = EXTRAS.iter().map(|e| e.name).collect();
        log::warn!("{var}: there is no feature '{n}'. Known: {}", names.join(", "));
    }
    all
}
pub fn extra(name: &str) -> Option<&'static ExtraInfo> {
    EXTRAS.iter().find(|e| e.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_is_in_order() {
        for (i, e) in EXTRAS.iter().enumerate() {
            assert_eq!(e.id as usize, i, "{}", e.name);
        }
    }
}
