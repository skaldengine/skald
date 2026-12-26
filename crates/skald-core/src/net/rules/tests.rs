use super::*;
use crate::{assets::Assets, scene::SceneDesc, world::World};
#[test]
fn mistakes_are_named() {
    let e = |t: &str| Rules::parse(t).err().map(|e| format!("{e:#}")).unwrap_or_default();
    assert!(e("playrs = 3").contains("playrs"));
    assert!(e("players = 65").contains("1 to 64"));
    assert!(e("model = \"rollback\"\nplayers = 9").contains("1 to 8"));
    assert!(e("[thing.a]\nmatch = \"hero\"").contains("tag:"));
    assert!(e("[thing.a]\nmatch = \"tag:x\"\nsend = [\"size\"]").contains("size"));
    assert!(e("[thing.a]\nmatch = \"tag:x\"\nfields = { h = \"0..\" }").contains("fields.h"));
    assert!(e("[thing.a]\nmatch = \"tag:x\"\nfor = \"team\"").contains("team"));
    assert!(e("[thing.a]\nmatch = \"tag:x\"\nopen = [\"team\"]").contains("sight"));
    assert!(e("[thing.a]\nmatch = \"tag:x\"\nsight = true\nopen = [\"team\"]").contains("no 'team'"));
    assert!(e("model = \"rollback\"\n[thing.a]\nmatch = \"tag:x\"\nsight = true").contains("sight"));
    assert!(e("[message.join]").contains("already"));
    assert!(e("with = [\"mach\"]").contains("match"));
    let own = Rules::parse("with = [\"match\"]\n[message.match_kit]\nfrom = \"client\"").unwrap();
    assert!(own.messages.iter().any(|m| m.name == "match_fire" && !m.reliable));
    assert!(own.messages.iter().any(|m| m.name == "match_kit" && m.args.is_empty()));
    let r =
        Rules::parse("[thing.a]\nmatch = \"tag:x\"\nfields = { h = \"0..9\", team = \"a|b\" }\n[state]\nn = \"0..5\"");
    let r = r.unwrap();
    assert_eq!((r.plans.len(), r.sorts.len(), r.state().fields.len()), (5, 4, 2));
    assert!(r.sorts[0].team == Some(r.sorts[0].own + 1) && r.plans[0].drift.is_some());
}
#[test]
fn a_name_is_found_in_a_group_too() {
    let r = Rules::parse("[thing.boss]\nmatch = \"name:boss\"").unwrap();
    let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
    let mut shared = |name: &str| {
        let id = w.add(name, "");
        r.sort_of(w.get(id).unwrap()).is_some()
    };
    assert!(shared("boss") && shared("arena/boss"));
    assert!(!shared("subboss") && !shared("boss/hat"));
}
