use super::args::Args;
use crate::{see::name::find, session::Session};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value};
use skald_core::world::{Entity, World};
use std::collections::BTreeSet;

struct Was {
    id: u32,
    visible: bool,
    unseen: bool,
}

pub fn framed(a: &Args, only: &[String]) -> Map<String, Value> {
    let mut all = a.0.clone();
    let chosen = ["at", "cam", "target"].iter().any(|k| all.contains_key(*k));
    if let (false, Some(first)) = (chosen, only.first()) {
        all.insert("at".into(), first.as_str().into());
    }
    all
}
pub fn alone<T>(s: &mut Session, only: &[String], work: impl FnOnce(&mut Session) -> Result<T>) -> Result<T> {
    if only.is_empty() {
        return work(s);
    }
    let was = hide(&mut s.e.game.world.borrow_mut(), only)?;
    let done = work(s);
    show(&mut s.e.game.world.borrow_mut(), was);
    done
}
fn hide(w: &mut World, only: &[String]) -> Result<Vec<Was>> {
    let mut keep = BTreeSet::new();
    for name in only {
        let top = find(w, name).with_context(|| {
            format!("'{name}' does not exist. 'skald query' lists what is there, several names go with commas")
        })?;
        keep.extend(w.tree.stretch(top.id));
    }
    let seen = w.entities.iter().any(|e| keep.contains(&e.id) && e.is_drawn() && shows(e));
    ensure!(seen, "Nothing of {} can be seen: it has no model, or it is hidden or switched off", only.join(", "));
    let rest: Vec<u32> = w.entities.iter().map(|e| e.id).filter(|id| !keep.contains(id)).collect();
    let mut was = vec![];
    for id in rest {
        let Some(e) = w.get_mut(id) else { continue };
        was.push(Was { id, visible: e.visible, unseen: e.unseen });
        if e.sprite.is_none() && (e.light.is_some() || e.fire.is_some()) {
            e.unseen = true;
        } else {
            e.visible = false;
        }
    }
    Ok(was)
}
fn show(w: &mut World, was: Vec<Was>) {
    for old in was {
        if let Some(e) = w.get_mut(old.id) {
            (e.visible, e.unseen) = (old.visible, old.unseen);
        }
    }
}
fn shows(e: &Entity) -> bool {
    !e.model.is_empty() || e.sprite.is_some() || e.char.is_some() || e.effect.is_some() || e.fire.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use skald_core::{
        assets::Assets,
        scene::{EntityDesc, SceneDesc},
    };

    fn names(all: &[&str]) -> Vec<String> {
        all.iter().map(|n| n.to_string()).collect()
    }
    #[test]
    fn what_stands_alone_is_framed_unless_a_view_is_given() {
        let only = names(&["well", "bucket"]);
        let at = |v: Value| framed(&Args(v.as_object().unwrap()), &only).get("at").cloned();
        assert_eq!(at(json!({ "only": "well,bucket", "side": "top" })), Some(json!("well")));
        assert_eq!(at(json!({ "only": "well", "at": "tree" })), Some(json!("tree")));
        assert_eq!(at(json!({ "only": "well", "cam": "0,1,2" })), None);
        assert_eq!(framed(&Args(json!({ "side": "top" }).as_object().unwrap()), &[]).get("at"), None);
    }
    #[test]
    fn everything_else_is_hidden_lamps_go_on_shining_and_all_of_it_comes_back() {
        let dir = std::env::temp_dir().join(format!("skald-only-{}", std::process::id()));
        let font = r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#;
        let game = "title = \"t\"\nstart = \"s\"\n";
        for (f, t) in [("games/t/game.toml", game), ("games/t/materials.toml", ""), ("cache/cooked/font.json", font)] {
            std::fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            std::fs::write(dir.join(f), t).unwrap();
        }
        let a = Assets::open(&skald_core::files::Workspace::flat(dir.clone()), "t").unwrap();
        let mut w = World::new(&a, "s", SceneDesc::default(), 7).unwrap();
        let mut spawn = |name: &str| w.spawn(&EntityDesc { name: name.into(), ..Default::default() }).unwrap();
        let (well, bucket, tree, lamp) = (spawn("well"), spawn("bucket"), spawn("tree"), spawn("lamp"));
        w.hang_in_place(bucket, Some(well)).unwrap();
        w.get_mut(lamp).unwrap().light = Some(Default::default());
        w.get_mut(tree).unwrap().visible = false;
        assert!(hide(&mut w, &names(&["well"])).is_err());
        assert!(hide(&mut w, &names(&["nobody"])).is_err());
        w.get_mut(bucket).unwrap().model = "bucket".into();
        w.get_mut(lamp).unwrap().model = "lamp".into();
        let look = |w: &World| {
            [well, bucket, tree, lamp].map(|id| {
                let e = w.get(id).unwrap();
                (e.visible, e.unseen)
            })
        };
        let before = look(&w);
        let was = hide(&mut w, &names(&["well"])).unwrap();
        assert_eq!(look(&w), [(true, false), (true, false), (false, false), (true, true)]);
        show(&mut w, was);
        assert_eq!(look(&w), before);
        let was = hide(&mut w, &names(&["bucket"])).unwrap();
        assert_eq!(look(&w)[..2], [(false, false), (true, false)]);
        show(&mut w, was);
        std::fs::remove_dir_all(dir).ok();
    }
}
