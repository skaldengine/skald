use crate::Group;

pub fn scripts() -> &'static str {
    "Do less in one frame: spread the work with go() and wait(), and do what need not happen in every frame only every \
     0.2 seconds"
}
pub fn searching() -> &'static str {
    "Search once, keep the result in a variable, and search again only now and then: \
     go(function() while true do foes = world:all(\"foe\") wait(0.5) end end)"
}
pub fn garbage() -> &'static str {
    "Do not make new tables and texts in every frame. Make them once outside of tick() and change what is inside"
}
pub fn shaders() -> &'static str {
    "While you develop this happens once after the start and after a changed shader. A finished game does it before the \
     first picture. If it comes back in every run, use the same material or effect somewhere at the start of the scene"
}
pub fn loading() -> &'static str {
    "Load it before it is needed: put what only a script creates into preload in game.toml, and call \
     world:prepare(\"scene\") some seconds before the next scene begins"
}
pub fn scene() -> &'static str {
    "Call world:prepare(\"scene\") some seconds before world:load(\"scene\"), then the change need not wait. A short \
     world.fade hides the rest"
}
pub fn zone() -> &'static str {
    "Make the zone smaller, or give it a larger near in [[zone]], so that it has more time to come"
}
pub fn lamps() -> &'static str {
    "Give the lamps a smaller range so that fewer of them reach the same place, and switch off those nobody sees"
}
pub fn driver() -> &'static str {
    "Nothing in the game was slower, so close other programs that use the graphics card, update its driver, and see \
     whether it happens again"
}
pub fn outside() -> &'static str {
    "This is no mistake of the game. If it happens often, look for a program that works in the background"
}
pub fn group(g: Group) -> &'static str {
    match g {
        Group::Scripts => scripts(),
        Group::Physics => {
            "Give things that move a simple collider (box, ball or capsule) instead of mesh, and do not let many of \
             them begin to fall in the same frame"
        }
        Group::Animation => "Let fewer characters be near the camera at once, and spawn them one after the other",
        Group::Thinking => "Let characters look for their ways one after the other instead of all in the same frame",
        Group::Sound => "Start fewer sounds in the same frame",
        Group::World => "Fewer things that burn, smoke, break or are simulated at the same time",
        Group::Loading => loading(),
        Group::Picture => {
            "Spawn many things over several frames, and put things that only stand around into [[scatter]] instead of \
             [[entity]]"
        }
        Group::Waiting => driver(),
        Group::Rest => "See skald perf cpu for every part of a frame",
    }
}
pub fn pass(name: &str) -> &'static str {
    let is = |all: &[&str]| all.iter().any(|a| name.starts_with(a));
    if is(&["lamps"]) {
        lamps()
    } else if is(&["light (rt)", "light", "world (rt)"]) {
        "Too many shadows and rays: set rt = false on small plants and things, and give lamps a smaller range"
    } else if is(&["far mirrors"]) {
        "A smaller mirror in view, a shorter mirror_reach, or the key only on real mirrors"
    } else if is(&["geometry", "select", "recheck"]) {
        "Fewer or simpler models in view: lower count or far in [[scatter]], and use coarser models for leaves and grass"
    } else if is(&["characters", "skin"]) {
        "Fewer characters near the camera"
    } else if is(&["particles", "effects", "veils", "haze", "smoke", "flow"]) {
        "Fewer and shorter effects at once. Large smoke close to the camera costs most"
    } else if is(&["water", "waves", "river", "open sea", "moving water"]) {
        "Water that fills less of the picture, a larger cell in sim, or graphics.water = \"low\""
    } else if is(&["glass"]) {
        "Less glass in view, fewer bounces, and thin for panes"
    } else if is(&["hair"]) {
        "Shorter hair, or a lower graphics.hair"
    } else if is(&["fog"]) {
        "Lower the quality of the fog, or compare with skald perf --without all"
    } else {
        "Lower graphics.preset or the resolution, and see skald docs performance for this pass"
    }
}
