use crate::{engine::Eye, session::Session};
use skald_render::Larger;

const MOST: usize = 8;

fn line(l: &Larger) -> String {
    let why = match l.why.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => l.why.concat(),
    };
    format!(
        "The material '{}' with the shader '{}' is drawn with a larger program than the smallest, because of {why}",
        l.material, l.shader
    )
}
fn lines(all: &[Larger]) -> Vec<String> {
    let more = all.len().saturating_sub(MOST);
    let rest = (more > 0).then(|| format!("{more} more materials that cover less of the picture"));
    all.iter().take(MOST).map(line).chain(rest).collect()
}
pub fn larger(s: &Session, e: &Eye) -> Vec<String> {
    let mut v = s.e.sees(e);
    e.turn(&mut v.cam);
    lines(&s.e.r.larger(&v))
}

#[test]
fn a_line_names_the_material_and_every_reason() {
    let of = |why: &[&'static str]| Larger { material: "wall".into(), shader: "ice".into(), why: why.into() };
    let head = "The material 'wall' with the shader 'ice' is drawn with a larger program than the smallest, because of";
    assert_eq!(line(&of(&["a.set"])), format!("{head} a.set"));
    assert_eq!(line(&of(&["a.set", "wear", "snow"])), format!("{head} a.set, wear and snow"));
    let all = lines(&(0..10).map(|_| of(&["b"])).collect::<Vec<_>>());
    assert_eq!((all.len(), all[8].as_str()), (9, "2 more materials that cover less of the picture"));
}
