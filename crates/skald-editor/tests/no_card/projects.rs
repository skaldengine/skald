use skald_editor::{
    egui::{
        Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, TouchPhase, pos2, vec2,
    },
    packages::One,
    projects::{
        Projects, Shelf,
        examples::{Example, ONLINE, Online},
        make::LOAD,
    },
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

struct Front(Projects, f64);
impl Front {
    fn frame(&mut self, events: Vec<Event>) {
        self.1 += 0.1;
        let all = Rect::from_min_size(Pos2::ZERO, vec2(1240.0, 800.0));
        self.0
            .frame(RawInput { screen_rect: Some(all), time: Some(self.1), events, ..Default::default() }, [1240, 800]);
    }
    fn click(&mut self, t: &str) {
        let pos = self.0.find_text(t).unwrap_or_else(|| panic!("'{t}' is not visible")).center();
        self.frame(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
            self.frame(vec![Event::PointerButton { pos, button, pressed, modifiers }]);
        }
        self.frame(vec![]);
        self.frame(vec![]);
    }
}
fn front(s: &Shelf) -> Front {
    let mut f = Front(Projects::new(s.clone()), 0.0);
    (0..4).for_each(|_| f.frame(vec![]));
    f
}
fn asks_there(dir: &Path, yes: bool, _: &dyn Fn(&str)) -> anyhow::Result<Vec<One>> {
    let asks = !yes && dir.to_string_lossy().contains("skald-asks");
    let lamps = One { name: "lamps".into(), version: "1.0.0".into(), by: "mira".into(), ..One::default() };
    Ok(if asks { vec![lamps] } else { vec![] })
}
fn until<T>(f: &mut Front, mut found: impl FnMut(&mut Projects) -> Option<T>) -> T {
    (0..3000)
        .find_map(|_| {
            std::thread::sleep(Duration::from_millis(20));
            f.frame(vec![]);
            found(&mut f.0)
        })
        .expect("nothing after a minute")
}
#[test]
fn packages_of_others_are_shown_before_a_new_project_loads_them() {
    LOAD.get_or_init(|| asks_there);
    let d = std::env::temp_dir().join(format!("skald-asks-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    let mut f = front(&Shelf::apart(&d));
    f.click("Empty");
    f.click("Create project");
    until(&mut f, |p| p.find_text("Load these packages?"));
    assert!(f.0.find_text("lamps 1.0.0").is_some() && f.0.chosen().is_none());
    f.click("Not now");
    assert!(f.0.find_text("It needs lamps, and nothing was loaded").is_some() && f.0.chosen().is_none());
    f.click("Load again");
    until(&mut f, |p| p.find_text("Load these packages?"));
    f.click("Yes, load them");
    assert_eq!(until(&mut f, Projects::chosen), d.join("projects/mygame"));
    std::fs::remove_dir_all(d).ok();
}
fn turn(f: &mut Front, lines: f32) {
    let (unit, delta, phase) = (MouseWheelUnit::Line, vec2(0.0, -lines), TouchPhase::Move);
    let (source, modifiers) = (MouseWheelSource::Wheel, Modifiers::NONE);
    f.frame(vec![Event::PointerMoved(pos2(700.0, 300.0))]);
    f.frame(vec![Event::MouseWheel { unit, delta, phase, source, modifiers }]);
}
fn example(name: &str, title: &str, why: Option<&str>) -> Example {
    let about = format!("the sentence of {name}");
    Example { name: name.into(), title: title.into(), about, picture: None, why_not: why.map(String::from) }
}
#[test]
fn a_project_can_begin_with_an_example() {
    ONLINE.get_or_init(|| Online {
        look: |_| {
            let all = vec![example("garden", "The Garden", None), example("later", "Later", Some("needs Skald 99"))];
            Ok((all, vec![]))
        },
        fetch: |at, name, what, say| {
            say(&format!("Loading {what} …"));
            let dir = at.join(name);
            std::fs::create_dir_all(&dir)?;
            std::fs::write(dir.join("game.toml"), format!("title = \"{what}\"\n"))?;
            Ok(dir)
        },
    });
    let d = std::env::temp_dir().join(format!("skald-begins-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    let mut f = front(&Shelf::apart(&d));
    turn(&mut f, 200.0);
    until(&mut f, |p| p.find_text("The Garden"));
    (0..20).for_each(|_| f.frame(vec![]));
    turn(&mut f, 200.0);
    (0..20).for_each(|_| f.frame(vec![]));
    assert!(f.0.find_text("Not for this Skald: needs Skald 99").is_some());
    f.click("Later");
    f.click("The Garden");
    f.click("Create project");
    let made = until(&mut f, Projects::chosen);
    assert_eq!(std::fs::read_to_string(made.join("game.toml")).unwrap(), "title = \"garden\"\n");
    std::fs::remove_dir_all(d).ok();
}
#[test]
fn a_screen_reader_gets_the_window_only_after_asking() {
    let d = std::env::temp_dir().join(format!("skald-voice-{}", std::process::id()));
    let mut p = Projects::new(Shelf::apart(&d));
    let mut told = |on: Option<bool>| {
        match on {
            Some(true) => p.ctx.enable_accesskit(),
            Some(false) => p.ctx.disable_accesskit(),
            None => {}
        }
        p.frame(RawInput::default(), [800, 600]).platform.accesskit_update.is_some()
    };
    assert_eq!([None, Some(true), Some(false)].map(&mut told), [false, true, false]);
    std::fs::remove_dir_all(d).ok();
}
#[test]
fn a_project_is_made_and_found_again() {
    let d = std::env::temp_dir().join(format!("skald-front-{}", std::process::id()));
    std::fs::remove_dir_all(&d).ok();
    let shelf = Shelf::apart(&d);
    let mut f = front(&shelf);
    f.click("Empty");
    f.click("Create project");
    let made: PathBuf = until(&mut f, Projects::chosen);
    assert_eq!(made, shelf.projects.join("mygame"));
    assert!(made.join("game.toml").is_file() && made.join("AGENTS.md").is_file());
    shelf.remember(&made);
    let mut f = front(&shelf);
    f.click("Mygame");
    assert_eq!(f.0.chosen(), Some(made.clone()));
    std::fs::remove_dir_all(&made).unwrap();
    let mut f = front(&shelf);
    assert!(f.0.find_text("This folder is gone").is_some());
    f.click("Remove the missing ones");
    assert!(shelf.paths().is_empty());
    std::fs::remove_dir_all(d).ok();
}
