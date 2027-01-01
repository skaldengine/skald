use super::larger::list;
use crate::{engine::Eye, session::Session};
use skald_render::Unpictured;

const MOST: usize = 8;

fn line(t: &Unpictured) -> String {
    let worn: Vec<String> = t.looks.iter().map(|(m, s)| format!("'{m}' (shader '{s}')")).collect();
    let worn = list(&worn.iter().map(String::as_str).collect::<Vec<_>>());
    let who =
        if t.looks.len() == 1 { format!("its material {worn} has") } else { format!("its materials {worn} have") };
    format!(
        "The tree '{}' stays a mesh at every distance, because {who} a shader of the game. Without one it becomes a \
         picture far away, which makes `geometry` cheaper",
        t.model
    )
}
fn lines(all: &[Unpictured]) -> Vec<String> {
    let more = all.len().saturating_sub(MOST);
    let rest = (more > 0).then(|| format!("{more} more trees that stay meshes for the same reason"));
    all.iter().take(MOST).map(line).chain(rest).collect()
}
pub fn without_picture(s: &Session, e: &Eye) -> Vec<String> {
    let mut v = s.e.sees(e);
    e.turn(&mut v.cam);
    lines(&s.e.r.unpictured(&v))
}

#[test]
fn a_tree_is_named_with_every_material_that_keeps_it_a_mesh() {
    let of = |looks: &[(&str, &str)]| Unpictured {
        model: "fir".into(),
        looks: looks.iter().map(|(m, s)| (m.to_string(), s.to_string())).collect(),
    };
    let one = line(&of(&[("needles", "sway")]));
    let head = "The tree 'fir' stays a mesh at every distance, because its";
    assert!(one.starts_with(&format!("{head} material 'needles' (shader 'sway') has a shader of the game.")), "{one}");
    let two = line(&of(&[("bark", "rough"), ("needles", "sway")]));
    let both = "materials 'bark' (shader 'rough') and 'needles' (shader 'sway') have a shader";
    assert!(two.starts_with(&format!("{head} {both}")), "{two}");
    let all = lines(&vec![of(&[("needles", "sway")]); 10]);
    assert_eq!((all.len(), all[8].as_str()), (9, "2 more trees that stay meshes for the same reason"));
}
