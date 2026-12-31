use crate::Renderer;
use skald_gpu::{Pipe, Pipelines};

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Making {
    pub draws: Vec<String>,
    pub begun: Vec<String>,
    pub in_line: Vec<String>,
    pub later: usize,
}

fn name(pl: &Pipelines, p: Pipe) -> String {
    let d = pl.desc(p);
    format!("{} [{}]", d.file, d.name)
}

impl Renderer {
    fn missing(&self) -> impl Iterator<Item = Pipe> {
        let pl = &self.pipelines;
        let there = self.passes.there();
        let geometry = there.and_then(|p| p.rays.as_ref()).map(|r| &r.geometry);
        let own = geometry.filter(|g| g.mine).and_then(|g| g.own?.wished);
        let ground = geometry.filter(|g| g.soil.own).and_then(|g| g.land_own?.wished);
        let light = there.map(|p| p.light(&self.quality, self.needed.decals || self.needed.clear));
        let own = own.into_iter().chain(ground);
        own.chain(light.into_iter().flatten()).filter(move |p| pl.is_begun(*p) || pl.is_in_line(*p))
    }
    pub fn draws_with_more(&self) -> bool {
        self.missing().next().is_some()
    }
    pub fn making(&self) -> Making {
        let pl = &self.pipelines;
        let missing: Vec<Pipe> = self.missing().collect();
        let names = |begun: bool| -> Vec<String> {
            missing.iter().filter(|p| pl.is_begun(**p) == begun).map(|p| name(pl, *p)).collect()
        };
        let rays = self.passes.there().and_then(|p| p.rays.as_ref());
        let own = rays.map(|r| &r.geometry).filter(|g| g.mine).and_then(|g| Some((g.own?, g.own_large)));
        let draws = own.into_iter().flat_map(|(o, large)| {
            let large = Some(o.shown[1]).filter(|_| large);
            [Some(o.shown[0]), large, o.lean].into_iter().flatten()
        });
        let soil = rays.map(|r| &r.geometry).filter(|g| g.soil.own);
        let draws = draws.chain(soil.and_then(|g| Some(g.land_own?.shown[g.soil.stuck as usize])));
        Making {
            draws: draws.filter(|p| pl.made(*p)).map(|p| name(pl, p)).collect(),
            begun: names(true),
            in_line: names(false),
            later: pl.beside_left().saturating_sub(missing.len()),
        }
    }
}
