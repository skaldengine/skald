use super::{
    aim::{self, Aim, Aims},
    finding::{Finding, Kind},
    page,
    sight::Sight,
    style,
    way::{End, Walker, Way},
};
use glam::Vec3;

fn finding(kind: Kind, at: Vec3, about: &str) -> Finding {
    let (scene, about) = ("s".into(), about.into());
    Finding { kind, scene, at, hero: at, text: String::new(), frame: 1, show: 1, t: 0.0, about }
}
#[test]
fn the_same_mistake_counts_once() {
    let a = finding(Kind::Stuck, Vec3::ZERO, "");
    assert!(a.same(&finding(Kind::Stuck, Vec3::X * 2.0, "")));
    assert!(!a.same(&finding(Kind::Stuck, Vec3::X * 9.0, "")));
    assert!(!a.same(&finding(Kind::CameraInWall, Vec3::ZERO, "")));
    // Ein unerreichbares Ziel ist überall dasselbe, ein anderes Ziel nicht
    let g = finding(Kind::Unreachable, Vec3::ZERO, "tower");
    assert!(g.same(&finding(Kind::Unreachable, Vec3::X * 90.0, "tower")));
    assert!(!g.same(&finding(Kind::Unreachable, Vec3::ZERO, "gate")));
}
#[test]
fn unknown_styles_are_named() {
    let e = style::pick(&["brave".into()]).unwrap_err().to_string();
    assert!(e.contains("brave") && e.contains("careful"), "{e}");
    assert_eq!(style::pick(&[]).unwrap().len(), 5);
}
#[test]
fn dying_teaches_but_nobody_becomes_perfect() {
    for mut s in style::STYLES {
        let first = s.skill;
        (0..100).for_each(|_| s.died());
        assert!(s.skill > first && s.skill <= 0.96, "{}", s.name);
    }
}
#[test]
fn a_message_cannot_end_the_page() {
    let r = serde_json::json!({ "text": "</script><b>" });
    let h = page::html(&r);
    assert_eq!(h.matches("</script>").count(), 1);
    assert!(h.contains("<\\/script>"));
}
#[test]
fn the_time_for_a_goal_starts_with_the_way_there() {
    let kind = aim::Kind::Goal(0);
    let gate =
        Aim { kind, name: "gate".into(), at: Vec3::X, radius: 1.0, act: None, stop: false, feet: true, since: 0.0 };
    let (mut a, mut s) = (Aims::default(), Sight::new());
    a.now = Some(gate);
    // Nach dem Ziel wird gefragt, bevor er losgeht
    a.known.entry("gate".into()).or_default();
    for t in [3.0, 9.0] {
        s.t = t;
        a.begin(&s);
        assert_eq!(a.known["gate"].begun, 3.0);
    }
}
#[test]
fn nobody_walks_without_a_figure() {
    // Ohne Figur gibt es keinen Schritt: das Raster bleibt bei der Startzelle und sagt das auch
    let home = crate::boot::home().unwrap();
    let root = skald_core::files::Workspace::shared(&home, &home);
    let Ok(a) = skald_core::assets::Assets::open(&root, "labor") else { return };
    let Ok(w) = skald_core::script::Game::world(&a, "start") else { return };
    let who = Walker { id: u32::MAX, t: 0.0, drop: 1.0 };
    let p = Way::default().to(&w, who, Vec3::ZERO, Vec3::X * 5.0, 1.0);
    assert_eq!((p.end, p.points.len()), (End::Closed, 1));
}
