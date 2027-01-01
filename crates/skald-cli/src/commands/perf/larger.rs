use crate::{engine::Eye, session::Session};
use skald_render::Larger;

const MOST: usize = 8;

pub(super) fn list(all: &[&str]) -> String {
    match all.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => all.concat(),
    }
}
fn line(l: &Larger) -> String {
    let help = format!(
        ". If the shader paints the whole surface itself, `shader_paints = true` in the material does away with {}",
        list(&l.spared)
    );
    format!(
        "The material '{}' with the shader '{}' is drawn with a larger program than the smallest, because of {}{}",
        l.material,
        l.shader,
        list(&l.why),
        if l.spared.is_empty() { "" } else { &help }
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
    let of = |why: &[&'static str]| {
        let [material, shader] = ["wall", "ice"].map(String::from);
        Larger { material, shader, why: why.into(), spared: vec![] }
    };
    let head = "The material 'wall' with the shader 'ice' is drawn with a larger program than the smallest, because of";
    assert_eq!(line(&of(&["a.set"])), format!("{head} a.set"));
    assert_eq!(line(&of(&["a.set", "wear", "snow"])), format!("{head} a.set, wear and snow"));
    let hint = line(&Larger { spared: vec!["a.set", "wind"], ..of(&["a.set", "contact", "wind"]) });
    assert!(hint.starts_with(&format!("{head} a.set, contact and wind. If the shader paints")), "{hint}");
    assert!(hint.ends_with("does away with a.set and wind"), "{hint}");
    let all = lines(&(0..10).map(|_| of(&["b"])).collect::<Vec<_>>());
    assert_eq!((all.len(), all[8].as_str()), (9, "2 more materials that cover less of the picture"));
}
