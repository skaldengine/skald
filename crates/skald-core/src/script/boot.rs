use super::{Script, SharedNet, access::Shared, code};
use crate::{
    assets::Assets,
    input::Replay,
    net::{Lasting, Net, Rules},
    world::World,
};
use anyhow::Result;
use skald_work::{part, rest, through, within};
use std::{cell::RefCell, rc::Rc, sync::Arc};

pub(super) fn load(a: &Assets, r: &Replay) -> Result<Running> {
    let mut w = build(a, &r.scene, r.seed)?;
    w.store = r.store.clone();
    w.desk.settings.saved = r.settings.clone();
    run(a, w, None, None)
}
pub(super) fn build(a: &Assets, scene: &str, seed: u64) -> Result<World> {
    through(raise(a, scene, seed)).map(|w| *w)
}
pub(super) async fn raise(a: &Assets, scene: &str, seed: u64) -> Result<Box<World>> {
    let work = async {
        let example = with_example(a, scene)?;
        let a = example.as_ref().unwrap_or(a);
        rest().await;
        let desc = a.scene(scene)?;
        rest().await;
        World::rise(a, scene, desc, seed).await
    };
    within("new world", work).await
}
fn with_example(a: &Assets, scene: &str) -> Result<Option<Assets>> {
    let models = a.example_models(scene)?;
    if models.iter().all(|m| a.models.contains_key(m)) {
        return Ok(None);
    }
    a.ready_unseen(&models)?;
    let mut a = a.clone();
    a.load_infos(&models)?;
    Ok(Some(a))
}
pub(super) type Running = (Shared, Script, Option<SharedNet>);
pub(super) fn run(a: &Assets, w: World, net: Option<SharedNet>, l: Option<Lasting>) -> Result<Running> {
    let file = w.scene.script.clone().unwrap_or_else(|| format!("scripts/{}.luau", w.scene_name));
    let mut w = w;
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
    let w = Rc::new(RefCell::new(w));
    let s = {
        part!("script begins");
        Script::new(a, &w, net.as_ref(), &file)
    };
    code::forget();
    let s = s?;
    w.borrow_mut().resume_tunes();
    w.borrow_mut().tend_zones(a, true)?;
    s.wire()?;
    if net.is_some() {
        s.files.borrow_mut().push(a.game.join("net.toml"));
    }
    Ok((w, s, net))
}
