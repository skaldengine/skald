use skald_work::Part;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub name: &'static str,
    pub depth: u8,
    pub calls: u32,
    pub ms: f32,
    pub own_ms: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub at: &'static str,
    pub function: &'static str,
    pub ms: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Search {
    pub at: &'static str,
    pub call: &'static str,
    pub calls: u32,
    pub things: u32,
    pub ms: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pass {
    pub name: &'static str,
    pub ms: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Memory {
    pub textures: u64,
    pub models: u64,
    pub sounds: u64,
    pub scripts: u64,
    pub card: u64,
    pub program: u64,
}
impl Memory {
    pub fn kinds(&self) -> [(&'static str, u64); 6] {
        [
            ("textures", self.textures),
            ("models", self.models),
            ("sounds", self.sounds),
            ("scripts", self.scripts),
            ("graphics card", self.card),
            ("program", self.program),
        ]
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drawn {
    pub things: u32,
    pub copies: u32,
    pub clusters: u32,
    pub triangles: u32,
    pub lamps: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Garbage {
    pub made: u64,
    pub freed: u64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub kind: &'static str,
    pub what: String,
    pub from: f32,
    pub ms: f32,
    pub bytes: u64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    pub nr: u64,
    pub at: f64,
    pub ms: f32,
    pub time: f32,
    pub scene: &'static str,
    pub rests: bool,
    pub sections: Vec<Section>,
    pub lines: Vec<Line>,
    pub searches: Vec<Search>,
    pub passes: Vec<Pass>,
    pub card_ms: f32,
    pub memory: Memory,
    pub drawn: Drawn,
    pub garbage: Garbage,
    pub events: Vec<Event>,
}
impl Frame {
    pub fn clear(&mut self) {
        self.sections.clear();
        self.lines.clear();
        self.searches.clear();
        self.passes.clear();
        self.events.clear();
        (self.nr, self.at, self.ms, self.time, self.scene, self.rests) = (0, 0.0, 0.0, 0.0, "", false);
        (self.memory, self.drawn, self.garbage) = Default::default();
        self.card_ms = 0.0;
    }
    pub fn take(&mut self, parts: &[Part]) {
        self.sections.extend(parts.iter().map(|p| Section {
            name: p.name,
            depth: p.depth.min(255) as u8,
            calls: p.calls,
            ms: p.ms,
            own_ms: p.own_ms,
        }));
    }
    pub fn main(&self) -> &[Section] {
        let end = self.sections.iter().skip(1).position(|s| s.depth == 0).map_or(self.sections.len(), |k| k + 1);
        &self.sections[..end]
    }
    pub fn beside(&self) -> &[Section] {
        &self.sections[self.main().len()..]
    }
    pub fn waited(&self) -> f32 {
        self.main().iter().filter(|s| s.name == crate::WAIT).map(|s| s.ms).sum()
    }
    pub fn work(&self) -> f32 {
        let whole = |s: &[Section]| s.first().map_or(0.0, |s| s.ms);
        let waited: f32 = self.beside().iter().filter(|s| s.name == crate::WAIT).map(|s| s.ms).sum();
        (whole(self.main()) - self.waited()).max(whole(self.beside()) - waited).max(0.0)
    }
}
impl Event {
    pub fn overlap(&self, frame_ms: f32) -> f32 {
        ((self.from + self.ms).min(frame_ms) - self.from.max(0.0)).max(0.0)
    }
}
