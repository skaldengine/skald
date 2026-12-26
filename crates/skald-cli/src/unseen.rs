use crate::{boot, commands::Args};
use anyhow::{Result, bail};
use skald_core::files::Workspace;
use skald_gpu::Gpu;
use std::sync::{Arc, OnceLock};

static WHY: OnceLock<String> = OnceLock::new();

const PICTURES: [(&str, &str); 4] = [
    ("look", "skald describe says in words what is in view, skald inspect what is wrong with it"),
    ("variants", "set one value with skald set and read it back with skald query or skald describe"),
    ("match", "skald describe says in words what is in view"),
    ("strip", "skald anim explain says how a figure moves, skald step and skald press run the game on"),
];
const MEASURED: [&str; 3] = ["memory", "savings", "budget"];

pub fn gpu(root: &Workspace, validate: bool, none: bool) -> Result<Arc<Gpu>> {
    let why = if none {
        "it was started with --no-gpu".into()
    } else {
        match boot::gpu(None, validate, root) {
            Ok(gpu) => {
                log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
                return Ok(gpu);
            }
            Err(e) => format!("{e:#}"),
        }
    };
    WHY.set(why).ok();
    log::info!("{}. Everything that answers in words works", none_here());
    skald_render::paper(true)
}
pub fn none() -> String {
    format!("none, {}", why())
}
fn none_here() -> String {
    format!("The game runs without a graphics card: {}", why())
}
fn why() -> &'static str {
    WHY.get().map_or("there is none", |w| w.trim_end_matches('.'))
}
pub fn allows(name: &str, a: &Args) -> Result<()> {
    let instead = match PICTURES.iter().find(|p| p.0 == name) {
        Some(p) => p.1,
        None if a.yes("picture") => "leave out --picture, the rest of the answer is in words",
        None if name == "perf" && a.text("what").is_none_or(|w| MEASURED.contains(&w)) => {
            "skald perf cpu and skald perf scripts measure what the processor does"
        }
        None => return Ok(()),
    };
    bail!("{name} needs a graphics card, and the game runs without one ({}). Instead: {instead}", why())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn said(name: &str, args: &Value) -> String {
        allows(name, &Args(args.as_object().unwrap())).map_or_else(|e| e.to_string(), |()| "fine".into())
    }
    #[test]
    fn only_pictures_are_refused_and_the_way_in_words_is_named() {
        assert!(said("look", &json!({})).contains("Instead: skald describe"));
        assert!(said("place", &json!({"picture": true})).contains("leave out --picture"));
        assert!(said("perf", &json!({})).contains("perf cpu") && said("perf", &json!({"what": "budget"})) != "fine");
        for (name, args) in [("perf", json!({"what": "cpu"})), ("place", json!({})), ("state", json!({}))] {
            assert_eq!(said(name, &args), "fine");
        }
    }
}
