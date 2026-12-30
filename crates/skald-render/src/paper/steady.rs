use super::{scenes::stain, stage::Stage};
use crate::{Instance, Still};
use anyhow::{Context, Result};
use glam::{Mat4, Vec3};
use std::{collections::BTreeMap, sync::Arc};

const COUNT: usize = 700;

fn table(s: &Stage) -> Vec<u8> {
    bytemuck::cast_slice(&s.r.lists.table).to_vec()
}
fn fill(s: &mut Stage) -> Result<()> {
    let like = s.view().instances.last().context("there is something in the scene")?.clone();
    for k in s.view().instances.len()..COUNT {
        let at = Vec3::new((k % 30) as f32 - 15.0, 0.0, -((k / 30) as f32));
        s.view()
            .instances
            .push(Instance { id: k as u32 + 1, ..Instance { xform: Mat4::from_translation(at), ..like.clone() } });
    }
    s.view().still = Still { epoch: 1, stamps: (10..10 + COUNT as u64).collect() };
    Ok(())
}
fn change(s: &mut Stage, k: usize, stamp: u64, with: impl FnOnce(&mut Instance)) {
    with(&mut s.view().instances[k]);
    s.view().still.stamps[k] = stamp;
}

#[test]
fn a_table_that_was_kept_is_the_one_that_would_be_made_anew() -> Result<()> {
    let mut s = Stage::plain()?;
    fill(&mut s)?;
    s.frames(4)?;
    for turn in 0..12u64 {
        let (k, stamp) = (turn as usize * 53 % COUNT, 5000 + turn);
        match turn % 6 {
            0 => change(&mut s, k, stamp, |i| i.xform.w_axis.x += 3.0),
            1 => change(&mut s, k, stamp, |i| i.tint[0] = 0.5),
            2 => change(&mut s, k, 0, |i| i.dissolve = 0.25),
            3 => {
                let paint = Some(Arc::new(BTreeMap::from([("ember".to_string(), "stone".to_string())])));
                change(&mut s, k, stamp, |i| i.paint = paint)
            }
            4 => change(&mut s, k, stamp, |i| i.decals = Some(Arc::new(vec![stain()]))),
            _ => s.look(0, Vec3::new(turn as f32, 2.0, 30.0)),
        }
        s.frames(2)?;
        let kept = table(&s);
        s.r.lists.steady = Default::default();
        s.frames(1)?;
        assert!(kept == table(&s), "turn {turn}");
    }
    Ok(())
}
#[test]
fn a_row_that_stands_is_not_written_again() -> Result<()> {
    let mut s = Stage::plain()?;
    fill(&mut s)?;
    s.frames(4)?;
    s.view().instances[300].tint[0] = 0.125;
    s.frames(1)?;
    assert_ne!(s.r.lists.table[300].tint[0], 0.125, "its stamp says that it is the same");
    s.view().cam.see_through = 2.0;
    s.frames(1)?;
    assert_eq!(s.r.lists.table[300].tint[0], 0.125, "who sees through things asks for every one of them");
    Ok(())
}
