use super::{Script, SharedNet, access::Shared, code};
use crate::{
    assets::{Assets, brought_in},
    input::Replay,
    net::{Lasting, Net, Rules},
    save::settled,
    world::World,
};
use anyhow::Result;
use skald_work::{Steps, part, rest, through, within};
use std::{cell::RefCell, rc::Rc, sync::Arc};

pub(super) fn load(a: &Assets, r: &Replay) -> Result<Running> {
    let mut w = build(a, &r.scene, &brought_in(&r.store), r.seed)?;
    w.store = settled(r.store.clone(), a.example_of(&r.scene));
    w.desk.settings.saved = r.settings.clone();
    run(a, w, None, None)
}
pub(super) fn build(a: &Assets, scene: &str, more: &[String], seed: u64) -> Result<World> {
    through(raise(a, scene, more, seed)).map(|w| *w)
}
pub(super) async fn raise(a: &Assets, scene: &str, more: &[String], seed: u64) -> Result<Box<World>> {
    let work = async {
        let example = a.example_with_models(scene)?;
        let a = example.as_ref().unwrap_or(a);
        rest().await;
        let knowing = a.knowing(scene, more).await?;
        let a = knowing.as_ref().unwrap_or(a);
        rest().await;
        let desc = a.scene_with(scene, more)?;
        rest().await;
        World::rise(a, scene, desc, seed).await
    };
    within("new world", work).await
}
pub(super) type Running = (Shared, Script, Option<SharedNet>);
pub(super) fn run(a: &Assets, w: World, net: Option<SharedNet>, l: Option<Lasting>) -> Result<Running> {
    let example = a.for_example(&w.scene_name)?;
    let a = example.as_ref().unwrap_or(a);
    let file = w.scene.script.clone().unwrap_or_else(|| format!("scripts/{}.luau", w.scene_name));
    let (mut w, mut t) = (w, Steps::new());
    w.speak(None)?;
    let net = match net {
        Some(n) => {
            n.borrow_mut().enter(&mut w);
            Some(n)
        }
        None => match Rules::load(a)? {
            Some(r) => {
                let mut n = Net::new(Arc::new(r), &a.game, &a.packs, &mut w);
                l.map_or(Ok(()), |l| n.adopt_world(l))?;
                Some(Rc::new(RefCell::new(n)))
            }
            None => None,
        },
    };
    w.restore()?;
    t.done("state");
    let w = Rc::new(RefCell::new(w));
    let s = {
        part!("script begins");
        Script::new(a, &w, net.as_ref(), &file)
    };
    code::forget();
    let s = s?;
    t.done("script");
    w.borrow_mut().resume_tunes();
    w.borrow_mut().tend_zones(a, true)?;
    s.wire()?;
    t.done("zones");
    if t.is_long() {
        log::info!("Scene '{}' began in {t}", w.borrow().scene_name);
    }
    if net.is_some() {
        s.files.borrow_mut().push(a.game.join("net.toml"));
    }
    Ok((w, s, net))
}
