use super::{beside::alone, *};
use crate::{
    dev::{By, Dev},
    session::Session,
};
use serde_json::Value;
use std::{fs::write, rc::Rc, thread::sleep};

const ROOM: &str = "[sky]\ntime = 8.0\n[[entity]]\nname = \"lamp\"\npos = [1, 2, 3]\nlight = { power = 20.0 }\n";

fn saved(d: &mut Dev, s: &mut Session, file: &Path, text: &str) -> Value {
    let before = d.last.as_ref().map(|l| l["id"].clone());
    let begin = Instant::now();
    write(file, text).unwrap();
    while d.last.as_ref().map(|l| l["id"].clone()) == before {
        assert!(begin.elapsed() < PATIENCE, "nobody noticed the file");
        d.pump(s).unwrap();
        sleep(Duration::from_millis(5));
    }
    d.develop(s).unwrap();
    d.last.clone().unwrap()
}

#[test]
fn a_saved_value_goes_into_the_running_world_and_a_new_thing_makes_it_again() {
    let _one = alone();
    let p = Place::new("saved");
    let file = p.0.join("games/t/scenes/room.toml");
    write(&file, ROOM).unwrap();
    let mut e = p.engine(Some("room"));
    frame(&mut e);
    let mut s = Session::new(e);
    s.paused = true;
    let mut d = Dev::start(&p.root(), "t", By::Dev).unwrap();
    let world = |s: &Session| Rc::as_ptr(&s.e.game.world) as usize;
    let lamp = |s: &Session| {
        let w = s.e.game.world.borrow();
        w.get(w.find("lamp").unwrap()).unwrap().pos.x
    };
    let (first, frames) = (world(&s), s.e.game.replay.frames.len());

    let evening = ROOM.replace("8.0", "19.5");
    let v = saved(&mut d, &mut s, &file, &evening);
    assert_eq!((v["errors"].as_array().map(Vec::len), world(&s)), (Some(0), first), "{v}");
    assert_eq!(s.e.game.world.borrow().scene.sky.as_ref().unwrap().time, 19.5);
    saved(&mut d, &mut s, &file, &evening.replace("[1, 2, 3]", "[5, 2, 3]"));
    assert_eq!((world(&s), lamp(&s)), (first, 5.0));

    let two = format!("{evening}[[entity]]\nname = \"mark\"\n");
    saved(&mut d, &mut s, &file, &two);
    assert_ne!(world(&s), first, "a new thing needs a new world");
    assert_eq!((lamp(&s), s.e.game.replay.frames.len()), (1.0, frames), "and the game stands where it was");

    let second = world(&s);
    s.e.game.eval("world:find('lamp').pos = v3(7, 2, 3)").unwrap();
    saved(&mut d, &mut s, &file, &two.replace("[1, 2, 3]", "[4, 2, 3]"));
    assert_ne!(world(&s), second, "a script holds the lamp");
    assert_eq!(lamp(&s), 7.0, "what it did is played again");
}
