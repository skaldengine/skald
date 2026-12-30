use super::{
    shapes::{ball, round},
    stage::Stage,
};
use crate::view::{I_GLASS, I_WIND};
use anyhow::Result;
use glam::Vec3;
use std::sync::Arc;

const COPIES: usize = 40;

#[test]
fn fields_of_the_same_models_share_what_is_known_about_them() -> Result<()> {
    let mut s = Stage::plain()?;
    s.wood()?;
    s.put("ember", Vec3::ZERO, Vec3::ONE)?;
    s.meadow("ember", 0.5);
    let wood = s.view().fields[0].clone();
    for k in 1..COPIES {
        let next = Arc::new(wood.moved(Vec3::Z * k as f32 * -3.0));
        s.view().fields.push(next);
    }
    s.frames(3)?;
    let fields = s.view().fields.clone();
    let tree = |s: &Stage| {
        let makes = &s.r.fields.makes;
        let mut of = makes.each(&s.views[0]).filter(|(f, _)| f.looks.models[0] == "tree").map(|f| f.1);
        let first = of.next().unwrap();
        assert!(of.all(|m| m == first));
        makes.all[first as usize].kinds(&|_| 7)[0]
    };
    assert_eq!((fields.len(), s.r.fields.makes.all.len()), (COPIES + 1, 2));
    let old = tree(&s);
    assert_eq!((old.mesh, old.sheet), (s.r.res.mesh_ids["tree"], 7));
    assert_eq!(old.flags & (I_WIND | I_GLASS), I_WIND);

    s.r.res.mesh("other", ball("stone", false)?)?;
    s.r.res.commit()?;
    assert!(!s.r.fields.makes.follow(&s.r.res, &fields), "another model says nothing new about these");
    s.r.res.mesh("tree", round("tree", ("glass", false), 2.0)?)?;
    s.r.res.commit()?;
    assert!(s.r.fields.makes.follow(&s.r.res, &fields));
    assert_ne!(tree(&s).flags & I_GLASS, 0, "the trees are of glass now");
    assert!(!s.r.fields.makes.follow(&s.r.res, &fields));
    assert!(s.r.fields.makes.follow(&s.r.res, &fields[1..]), "one is gone");
    s.frames(2)
}
