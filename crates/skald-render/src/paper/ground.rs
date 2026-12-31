use super::{Host, stage::Stage};
use crate::{LandLook, LandStream};
use anyhow::{Result, bail, ensure};
use glam::Vec3;
use skald_land::{Flora, Land, LandDesc, Sources};
use std::{sync::Arc, time::Duration};

const HILL: &str = "size = 64\nbase = 2\nhorizon = 300\n[[ground]]\nname = \"meadow\"\nmaterial = { set = \"\" }\n";

#[test]
fn the_ground_knows_what_every_piece_took() -> Result<()> {
    let mut s = Stage::on(Host::Weak, None)?;
    let desc = LandDesc::parse(&[("hill.toml".into(), HILL.into())])?;
    let land = Arc::new(Land::new(desc, &Sources { read: &|n| bail!("no file {n}"), keep: None })?);
    let flora = Arc::new(Flora::new(&land, |b| bail!("no biome {b}"))?);
    let gpu = s.r.gpu.clone();
    let mut l = LandStream::new(&gpu, &mut s.r.res, (land, &flora, &[]), LandLook::default(), 1.0)?;
    ensure!(l.arrive_ground(&mut s.r.res, &[Vec3::Y * 5.0], Duration::MAX)?);
    let c = l.cost();
    ensure!(c.tiles > 0 && c.tiles == l.count().0, "{} pieces are there: {c:?}", l.count().0);
    ensure!((1..=c.tiles).contains(&c.uploads) && c.card.times >= c.uploads, "{c:?}");
    ensure!(c.threads >= 2 && !c.making.work.is_zero() && c.card.all <= c.sending.time, "{c:?}");
    ensure!(l.cost().tiles == 0, "the next jump begins to count again");
    l.free(&mut s.r.res);
    Ok(())
}
