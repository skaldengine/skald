//! Das Startfenster: anlegen und wiederfinden, ohne Grafikkarte.
use skald_editor::{
    egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect, vec2},
    projects::{Projects, Shelf},
};
use std::{path::PathBuf, time::Duration};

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
    let made: PathBuf = (0..3000)
        .find_map(|_| {
            std::thread::sleep(Duration::from_millis(20));
            f.frame(vec![]);
            f.0.chosen()
        })
        .expect("no project after a minute");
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
