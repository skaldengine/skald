use crate::{
    Renderer,
    frame::{Numbers, Share},
};

const LAND: &str = "landscape";
const FAR: &str = "distant trees";

#[derive(Clone, Debug, PartialEq)]
pub struct Coat {
    pub name: String,
    pub shader: Option<String>,
    pub pixels: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Counted {
    pub models: Vec<(String, Share)>,
    pub materials: Vec<Coat>,
}
impl Counted {
    fn of(n: Numbers, names: Vec<String>, looks: Vec<(String, Option<String>)>) -> Self {
        let mut models: Vec<_> = names.into_iter().zip(n.meshes).chain([(LAND.into(), n.land)]).collect();
        models.retain(|m| m.1 != Share::default());
        models.sort_by_key(|m| std::cmp::Reverse((m.1.triangles, m.1.pixels)));
        let coat = |((name, shader), pixels)| Coat { name, shader, pixels };
        let rest = [(LAND, n.land_pixels), (FAR, n.far_pixels)];
        let rest = rest.map(|(name, pixels)| Coat { name: name.into(), shader: None, pixels });
        let mut materials: Vec<_> = looks.into_iter().zip(n.materials).map(coat).chain(rest).collect();
        materials.retain(|m| m.pixels > 0);
        materials.sort_by_key(|m| std::cmp::Reverse(m.pixels));
        Self { models, materials }
    }
}
impl Renderer {
    pub fn counted(&self) -> Option<Counted> {
        let n = self.passes.there()?.rays.as_ref()?.geometry.tally.numbers()?;
        let mut names = vec!["a model without a name".to_string(); n.meshes.len()];
        for (name, id) in &self.res.mesh_ids {
            names.get_mut(*id as usize).into_iter().for_each(|n| n.clone_from(name));
        }
        let look = |id| {
            let (name, desc) = self.res.named(id as u32);
            (name.clone(), desc.shader.clone())
        };
        let looks = (0..n.materials.len()).map(look).collect();
        Some(Counted::of(n, names, looks))
    }
}

#[test]
fn what_costs_most_comes_first_and_what_is_not_there_is_left_out() {
    let share = |triangles, pixels| Share { triangles, clusters: 1, pixels };
    let n = Numbers {
        meshes: vec![share(10, 900), Share::default(), share(500, 3)],
        land: share(70, 40),
        materials: vec![5, 0, 800],
        land_pixels: 40,
        far_pixels: 0,
    };
    let looks = [("bark", Some("bark")), ("moss", None), ("stone", None)];
    let looks = looks.map(|(n, s)| (n.to_string(), s.map(String::from))).to_vec();
    let c = Counted::of(n, ["fir", "gone", "rock"].map(String::from).to_vec(), looks);
    assert_eq!(c.models.iter().map(|m| m.0.as_str()).collect::<Vec<_>>(), ["rock", LAND, "fir"]);
    let materials: Vec<_> = c.materials.iter().map(|m| (m.name.as_str(), m.shader.as_deref(), m.pixels)).collect();
    assert_eq!(materials, [("stone", None, 800), (LAND, None, 40), ("bark", Some("bark"), 5)]);
}
