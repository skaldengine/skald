use super::super::{
    cells::{Seen, Tie, Way},
    stage::Stage,
};
use crate::{
    save::is_sound,
    scene::object::Place,
    world::{Entity, Link, World},
};
use anyhow::{Result, ensure};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hold {
    Free,
    Carried,
    Waits,
}
pub(super) fn hang(w: &mut World, stage: &Stage, ent: u32, s: &Seen) -> Hold {
    let was = w.tree.parent(ent);
    let hold = follow(w, stage, ent, s);
    if w.tree.parent(ent) != was {
        w.renew_names(ent);
    }
    hold
}
fn follow(w: &mut World, stage: &Stage, ent: u32, s: &Seen) -> Hold {
    let Some(tie) = s.tie() else {
        return if w.hung(ent).is_some() { Hold::Carried } else { Hold::Free };
    };
    if w.tree.link(ent).active == tie.idle {
        report(w.activate(ent, !tie.idle));
    }
    let home = stage.homes.get(&ent).copied();
    let up = match tie.way {
        Way::Home => home.and_then(|h| h.0.parent),
        Way::Nowhere => None,
        Way::Below(name) => match stage.find(w, name) {
            Some(up) => Some(up),
            None => return Hold::Waits,
        },
    };
    let Some(up) = up else {
        let own = w.tree.parent(ent).is_some_and(|up| stage.name_of(w, up).is_none());
        if own {
            return Hold::Carried;
        }
        w.let_go(ent);
        return Hold::Free;
    };
    if w.get(up).is_none() {
        return Hold::Carried;
    }
    let first = home.filter(|_| tie.way == Way::Home);
    if tie.loose != first.is_some_and(|h| !h.1) {
        if w.tree.parent(ent) != Some(up) || !w.tree.link(ent).socket.is_root() {
            report(w.hang_in_place(ent, Some(up)));
        }
        return Hold::Free;
    }
    let done = match first {
        Some((link, _)) => fasten(w, ent, link),
        None => told(w, ent, up, &tie, s),
    };
    report(done);
    Hold::Carried
}
fn told(w: &mut World, ent: u32, up: u32, tie: &Tie, s: &Seen) -> Result<()> {
    let is = w.tree.link(ent);
    let size = match is.parent {
        Some(old) if old == up => is.local.scale,
        _ => w.place_now(ent).seen_from(w.place_now(up)).scale,
    };
    let Some(local) = s.local(size) else { return Ok(()) };
    fasten(w, ent, Link { parent: Some(up), local, socket: tie.socket, active: true })
}
fn fasten(w: &mut World, ent: u32, link: Link) -> Result<()> {
    let is = w.tree.link(ent);
    if (is.parent, is.local, is.socket) == (link.parent, link.local, link.socket) {
        return Ok(());
    }
    let up = link.parent.map_or_else(Place::default, |up| w.place_now(up));
    ensure!(is_sound(up.below(link.local)), "the server names a place that is not a possible one");
    w.hang_below(ent, link.parent, link.local, link.socket)
}
fn report(done: Result<()>) {
    if let Err(e) = done {
        log::debug!("net: {e:#}");
    }
}
pub(super) fn spare(w: &mut World, stage: &Stage, ent: u32) {
    for id in w.tree.stretch(ent) {
        let shared = stage.live.contains_key(&id) || stage.far.contains_key(&id);
        if id != ent && shared && w.tree.above(id).any(|up| up == ent) {
            w.let_go(id);
        }
    }
}
pub(super) fn keep_sound(w: &mut World, stage: &Stage) {
    w.settle();
    let odd = |id: &u32| w.get(*id).is_some_and(|e| e.is_child() && !is_sound(e.world_place()));
    let all: Vec<u32> = stage.live.keys().copied().filter(odd).collect();
    for id in all {
        log::debug!("net: the server names a place that is not a possible one");
        w.let_go(id);
        w.place_object(id, Place::default());
    }
}
pub(super) fn follow_own_place(w: &mut World, ent: u32) {
    if w.tree.parent(ent).is_some()
        && let Some(place) = w.get(ent).map(Entity::world_place)
    {
        w.place_object(ent, place);
    }
}

#[cfg(test)]
mod tests;
