use crate::{
    Instance, Renderer, View,
    frame::{RayPasses, things},
};
use skald_gpu::PartTime;

type Why = fn(&Renderer, &RayPasses, &View) -> Vec<&'static str>;
const STEPS: [(&str, &[&str], Why); 2] = [
    ("materials_own", &["own_gather"], no_shader),
    ("materials_slim", &["resolve_fine", "with a shader, layers and paint"], all_slim),
];
const LATE: &str = "its program is not made yet";
const NO_RAYS: &str = "only a card that draws with rays has its program";
const UNKNOWN: &str = "its program did not run, and nothing known explains it. Please report that";

fn marks(v: &View) -> Vec<&'static str> {
    let stuck = !v.decals.is_empty() || things(v).iter().any(Instance::is_marked);
    let all = [
        (stuck, "a decal anywhere in the picture takes the program that knows decals"),
        (v.env.contact.is_some(), "[env.contact] takes the program that knows contact"),
    ];
    all.into_iter().filter(|a| a.0).map(|a| a.1).collect()
}
fn no_shader(_: &Renderer, _: &RayPasses, _: &View) -> Vec<&'static str> {
    vec!["nothing in the picture wears a shader of the game"]
}
fn all_slim(r: &Renderer, p: &RayPasses, v: &View) -> Vec<&'static str> {
    let g = &p.geometry;
    let large = g.own.filter(|_| g.mine && g.own_large).map(|o| o.shown[1]);
    if large.is_some_and(|p| !r.pipelines.made(p)) {
        vec![LATE]
    } else if g.fine {
        marks(v)
    } else {
        vec!["no layer in the picture ends at a distance, and no shader of the game needs the large program"]
    }
}

impl Renderer {
    pub fn idle(&self, saving: &str, v: &View, ran: &[PartTime]) -> Option<String> {
        let (_, steps, why) = STEPS.iter().find(|s| s.0 == saving)?;
        let is = |p: &PartTime, step: &str| p.part == step || p.program.ends_with(&format!("[{step}]"));
        if ran.iter().any(|p| steps.iter().any(|s| is(p, s))) {
            return None;
        }
        let rays = self.passes.there().and_then(|p| p.rays.as_ref());
        let all = rays.map_or_else(|| vec![NO_RAYS], |p| why(self, p, v));
        Some(if all.is_empty() { UNKNOWN.into() } else { all.join(", and ") })
    }
}
