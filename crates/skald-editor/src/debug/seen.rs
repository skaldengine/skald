use skald_core::script::debug::{self, Course, Frame, Item, Stop};
use std::{
    collections::{BTreeSet, HashMap},
    rc::Rc,
};

pub type Inside = Rc<Result<Vec<Item>, String>>;

#[derive(Default)]
pub struct Seen {
    pub stop: Option<Stop>,
    pub courses: Vec<Course>,
    pub course: u32,
    pub frames: Vec<Frame>,
    pub frame: u32,
    pub scopes: Vec<Item>,
    pub said: Option<Result<Item, String>>,
    items: HashMap<u32, Inside>,
}
impl Seen {
    pub fn at(stop: Stop) -> Self {
        let mut s = Self { stop: Some(stop), courses: debug::courses(), ..Default::default() };
        s.choose(1);
        s
    }
    pub fn choose(&mut self, course: u32) {
        self.course = course;
        self.frames = debug::stack(course);
        let own = self.frames.iter().find(|f| !f.engine).or(self.frames.first());
        self.look(own.map_or(0, |f| f.id));
    }
    pub fn look(&mut self, frame: u32) {
        (self.frame, self.said) = (frame, None);
        self.renew();
    }
    pub fn renew(&mut self) {
        self.scopes = debug::scopes(self.frame);
        self.items.clear();
    }
    pub fn inside(&mut self, n: u32) -> Inside {
        let read = || Rc::new(debug::open(n).map_err(|e| format!("{e:#}")));
        self.items.entry(n).or_insert_with(read).clone()
    }
    pub fn now(&self) -> Option<&Frame> {
        self.frames.iter().find(|f| f.id == self.frame)
    }
    pub fn is_innermost(&self) -> bool {
        self.course == 1 && self.frames.iter().find(|f| !f.engine).is_some_and(|f| f.id == self.frame)
    }
    pub fn calculate(&mut self, text: &str) -> bool {
        let said = debug::evaluate(self.frame, text).map_err(|e| format!("{e:#}"));
        let good = said.is_ok();
        self.said = Some(said);
        self.renew();
        good
    }
}

pub struct Unfolded(BTreeSet<String>);
impl Default for Unfolded {
    fn default() -> Self {
        Self(["Locals", "Captured"].map(String::from).into())
    }
}
impl Unfolded {
    pub fn has(&self, path: &str) -> bool {
        self.0.contains(path)
    }
    pub fn turn(&mut self, path: &str) {
        if !self.0.remove(path) {
            self.0.insert(path.into());
        }
    }
}
