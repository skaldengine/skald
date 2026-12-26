use super::support::{frame, game};
use skald_core::{
    assets::Assets,
    script::{
        Game,
        debug::{self, Break, Go, Held, Item, Placed, Stop, Turn},
    },
};

pub const FILE: &str = "scripts/s.luau";
const SIZE: [u32; 2] = [1920, 1080];

pub struct Stage {
    pub a: Assets,
    pub g: Game,
    pub wrong: Option<String>,
    held: Option<Held>,
    text: String,
}
impl Stage {
    pub fn new(name: &str, text: &str) -> Self {
        Self::with(name, text, &[])
    }
    pub fn with(name: &str, text: &str, more: &[(&str, &str)]) -> Self {
        debug::attach(true);
        let own = [("scenes/s.toml", ""), (FILE, text)];
        let a = game(&format!("debug_{name}"), &[&own[..], more].concat());
        let g = Game::new(&a, "s", Default::default()).unwrap();
        Self { a, g, wrong: None, held: None, text: text.into() }
    }
    pub fn mark(&self, all: Vec<Break>) -> Vec<Placed> {
        debug::place(FILE, &self.text, all).unwrap()
    }
    pub fn lines(&self, lines: &[u32]) {
        let placed = self.mark(lines.iter().map(|l| Break { line: *l, ..Default::default() }).collect());
        assert!(placed.iter().zip(lines).all(|(p, l)| p.ok && p.line == *l), "{placed:?}");
    }
    pub fn step(&mut self) -> Option<Stop> {
        let t = debug::turn(&mut self.g, &self.a, frame(), SIZE);
        self.took(t)
    }
    pub fn steps(&mut self, most: usize) -> Option<Stop> {
        (0..most).find_map(|_| self.step())
    }
    pub fn until(&mut self) -> Stop {
        self.steps(200).expect("nothing stops the script")
    }
    pub fn go(&mut self, go: Go) -> Option<Stop> {
        let t = self.held.take().expect("the script is not stopped").go(&mut self.g, go);
        self.took(t).or_else(|| if go == Go::On { None } else { self.steps(200) })
    }
    pub fn line(&mut self, go: Go) -> u32 {
        self.go(go).expect("nothing stops the script").line
    }
    pub fn finish(&mut self) {
        self.held.take().expect("the script is not stopped").finish(&mut self.g).unwrap();
    }
    fn took(&mut self, t: Turn) -> Option<Stop> {
        match t {
            Turn::Stopped(h) => {
                self.held = Some(h);
                Some(debug::stopped().expect("a stop says where"))
            }
            Turn::Done(r) => {
                assert_eq!(debug::stopped(), None);
                self.wrong = r.err().map(|e| format!("{e:#}")).or(self.wrong.take());
                None
            }
        }
    }
}
pub fn value(text: &str) -> String {
    debug::evaluate(0, text).unwrap_or_else(|e| panic!("{text}: {e:#}")).text
}
pub fn inside(name: &str) -> Vec<Item> {
    let all = debug::scopes(0);
    debug::open(all.iter().find(|s| s.name == name).unwrap().inside).unwrap()
}
pub fn names(all: &[Item]) -> Vec<String> {
    all.iter().map(|i| format!("{} {}", i.name, i.text)).collect()
}
