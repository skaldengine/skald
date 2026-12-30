use super::Errors;
use skald_core::assets::Assets;
use skald_land::desc::BiomeDesc;
use std::collections::BTreeSet;

pub fn lands(a: &Assets, err: &mut Errors) {
    let lands = a.list("lands", "toml");
    if lands.is_empty() {
        return;
    }
    let moods: BTreeSet<String> = a.list("moods", "toml").into_iter().collect();
    let mats: Option<BTreeSet<String>> = a.materials().ok().map(|all| all.into_iter().map(|m| m.0).collect());
    for n in &lands {
        let at = |e: String| format!("lands/{n}.toml: {e}");
        let d = match a.land_desc(n) {
            Ok(d) => d,
            Err(e) => {
                err.insert(format!("{e:#}"));
                continue;
            }
        };
        for r in &d.region {
            if !r.mood.is_empty() && !moods.contains(&r.mood) {
                err.insert(at(format!("[[region]] '{}': there is no moods/{}.toml", r.name, r.mood)));
            }
        }
        let bare = d.volume.iter().find(|v| !v.off).filter(|_| d.ground.is_empty());
        if let Some(v) = bare.filter(|_| mats.as_ref().is_some_and(|all| !all.contains("rock"))) {
            err.insert(at(format!(
                "[[volume]] '{}' is made of the material 'rock', which is missing in materials.toml. Add it there, or \
                 a [[ground]] with sides = true to the land",
                v.name
            )));
        }
        for s in &d.spline {
            let kerb = s.kerb.iter().map(|k| &k.material);
            let wires = s.place.iter().filter_map(|p| Some(&p.wires.as_ref()?.material));
            for m in [&s.surface, &s.material, &s.bridge].into_iter().chain(kerb).chain(wires).filter(|m| !m.is_empty())
            {
                if mats.as_ref().is_some_and(|all| !all.contains(m)) {
                    err.insert(at(format!("[[spline]] '{}': there is no material '{m}'", s.name)));
                }
            }
            for p in s.place.iter().filter(|p| !p.model.is_empty() && !a.cook.has_mesh(&p.model)) {
                err.insert(at(format!("[[spline]] '{}': there is no model '{}'", s.name, p.model)));
            }
        }
        for b in &d.biome {
            biome(a, &b.file, err);
        }
    }
}
fn biome(a: &Assets, name: &str, err: &mut Errors) {
    let file = format!("biomes/{name}.toml");
    let d: BiomeDesc = match a.toml(&file) {
        Ok(d) => d,
        Err(e) => {
            err.insert(format!("{e:#}"));
            return;
        }
    };
    let models = d.plant.iter().flat_map(|p| &p.models).chain(d.grass.iter().flat_map(|g| &g.models));
    for m in models.filter(|m| !a.cook.has_mesh(m)) {
        err.insert(format!("{file}: there is no model '{m}'"));
    }
}
