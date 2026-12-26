use super::Errors;
use skald_core::{assets::Assets, files, scene::SceneDesc};

const USUAL: &str = "terrain.hgt";

pub fn missing(a: &Assets) -> Option<String> {
    let n = &a.info.height;
    (a.height.is_none() && !n.is_empty() && n != USUAL)
        .then(|| format!("game.toml, height: the height map {n} is missing in {}", a.game.display()))
}
pub fn skies(a: &Assets, err: &mut Errors) {
    for s in a.list("scenes", "toml") {
        let Ok(sky) = SceneDesc::head(a, &s).map(|d| d.env.sky_image) else { continue };
        if sky.is_empty() {
            continue;
        }
        let (raw, cooked) = a.cook.sky_files(&sky);
        if !files::exists(raw) && !files::exists(cooked) {
            err.insert(format!(
                "scenes/{s}.toml, sky_image: the sky '{sky}' is missing, it belongs into skies/{sky}.hdr"
            ));
        }
    }
}
pub fn hints(a: &Assets) -> Vec<String> {
    if a.height.is_some() || a.info.height != USUAL {
        return vec![];
    }
    let stands = |s: &String| {
        SceneDesc::load(a, s).is_ok_and(|d| {
            d.height.is_none() && d.land.is_none() && (!d.scatter.is_empty() || d.descs().any(|e| e.ground))
        })
    };
    let all: Vec<_> = a.list("scenes", "toml").into_iter().filter(stands).collect();
    if all.is_empty() {
        return vec![];
    }
    vec![format!(
        "Hint: there is no height map {USUAL}, so the ground is flat at y = 0. These scenes put things on it: {}. \
         If that is meant, write height = \"\" into game.toml",
        all.join(", ")
    )]
}
