use crate::{Format, check};
use anyhow::Result;
use std::ops::Deref;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Buffer(usize),
    Image(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Blend {
    Off,
    Premul,
    Add,
    Multiply,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Counted {
    pub buffer: Slot,
    pub offset: u64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Target {
    pub image: Slot,
    pub clear: Option<[f32; 4]>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Depth {
    pub image: Slot,
    pub clear: Option<f32>,
    pub writes: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Draw {
    pub name: &'static str,
    pub file: &'static str,
    pub entries: [&'static str; 2],
    pub blend: Blend,
    pub one_sided: bool,
    pub counted: Option<Counted>,
    pub sheets: u32,
}
impl Draw {
    pub fn new(name: &'static str, file: &'static str, entries: [&'static str; 2]) -> Self {
        Self { name, file, entries, blend: Blend::Off, one_sided: false, counted: None, sheets: 0 }
    }
    pub fn blend(self, blend: Blend) -> Self {
        Self { blend, ..self }
    }
    pub fn one_sided(self) -> Self {
        Self { one_sided: true, ..self }
    }
    pub fn sheets(self, sheets: u32) -> Self {
        Self { sheets, ..self }
    }
    pub fn counted(self, buffer: Slot, offset: u64) -> Self {
        Self { counted: Some(Counted { buffer, offset }), ..self }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Does {
    Compute { file: &'static str, entry: &'static str, group: [u32; 3], counted: Option<Counted> },
    Raster { targets: Vec<Target>, depth: Option<Depth>, draws: Vec<Draw> },
}

#[derive(Clone, PartialEq, Debug)]
pub struct Step {
    pub reads: Vec<Slot>,
    pub writes: Vec<Slot>,
    pub does: Does,
}
impl Step {
    pub fn compute(file: &'static str, entry: &'static str, group: [u32; 3]) -> Self {
        Self { reads: vec![], writes: vec![], does: Does::Compute { file, entry, group, counted: None } }
    }
    pub fn compute_counted(
        file: &'static str,
        entry: &'static str,
        group: [u32; 3],
        buffer: Slot,
        offset: u64,
    ) -> Self {
        let counted = Some(Counted { buffer, offset });
        Self { reads: vec![], writes: vec![], does: Does::Compute { file, entry, group, counted } }
    }
    pub fn raster(targets: &[Target], depth: Option<Depth>, draws: &[Draw]) -> Self {
        let does = Does::Raster { targets: targets.to_vec(), depth, draws: draws.to_vec() };
        Self { reads: vec![], writes: vec![], does }
    }
    pub fn reads(self, slots: &[Slot]) -> Self {
        Self { reads: slots.to_vec(), ..self }
    }
    pub fn writes(self, slots: &[Slot]) -> Self {
        Self { writes: slots.to_vec(), ..self }
    }
    pub fn name(&self) -> &'static str {
        match &self.does {
            Does::Compute { entry, .. } => entry,
            Does::Raster { draws, .. } => draws.first().map_or("nothing", |d| d.name),
        }
    }
    pub fn jobs(&self) -> usize {
        match &self.does {
            Does::Compute { .. } => 1,
            Does::Raster { draws, .. } => draws.len(),
        }
    }
    pub fn counted(&self) -> impl Iterator<Item = Counted> {
        let (one, draws) = match &self.does {
            Does::Compute { counted, .. } => (*counted, Default::default()),
            Does::Raster { draws, .. } => (None, &draws[..]),
        };
        one.into_iter().chain(draws.iter().filter_map(|d| d.counted))
    }
    pub fn drawn_on(&self) -> impl Iterator<Item = Slot> {
        let (targets, depth) = match &self.does {
            Does::Compute { .. } => (Default::default(), None),
            Does::Raster { targets, depth, .. } => (&targets[..], *depth),
        };
        targets.iter().map(|t| t.image).chain(depth.map(|d| d.image))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Go {
    Skip,
    Over([u32; 3]),
    Draw { corners: u32, copies: u32 },
    Counted,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Plan {
    pub name: &'static str,
    pub buffers: Vec<&'static str>,
    pub images: Vec<(&'static str, Format)>,
    pub values: usize,
    pub steps: Vec<Step>,
    pub also: Vec<Format>,
}
impl Plan {
    pub fn new<Values>(name: &'static str) -> Self {
        Self { name, buffers: vec![], images: vec![], values: size_of::<Values>(), steps: vec![], also: vec![] }
    }
    pub fn draws_also_on(&mut self, format: Format) {
        self.also.push(format);
    }
    pub fn buffer(&mut self, name: &'static str) -> Slot {
        self.buffers.push(name);
        Slot::Buffer(self.buffers.len() - 1)
    }
    pub fn image(&mut self, name: &'static str, format: Format) -> Slot {
        self.images.push((name, format));
        Slot::Image(self.images.len() - 1)
    }
    pub fn step(&mut self, step: Step) {
        self.steps.push(step);
    }
    pub fn done(self) -> Result<Pass> {
        let all = 0..self.images.len();
        let used = |i: &usize| {
            let slot = Slot::Image(*i);
            self.steps.iter().any(|s| s.reads.contains(&slot) || s.writes.contains(&slot))
        };
        let changed = |i: &usize| {
            let slot = Slot::Image(*i);
            self.steps.iter().any(|s| s.writes.contains(&slot) || s.drawn_on().any(|t| t == slot))
        };
        let (numbers, changes) = (all.clone().filter(used).collect(), all.filter(changed).collect());
        let pass = Pass { plan: self, numbers, changes };
        check::pass(&pass)?;
        Ok(pass)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Pass {
    plan: Plan,
    numbers: Vec<usize>,
    changes: Vec<usize>,
}
impl Deref for Pass {
    type Target = Plan;
    fn deref(&self) -> &Plan {
        &self.plan
    }
}
impl Pass {
    pub fn numbers(&self) -> &[usize] {
        &self.numbers
    }
    pub fn changes(&self) -> &[usize] {
        &self.changes
    }
    pub fn block(&self) -> usize {
        self.buffers.len() * 8 + self.values + self.numbers.len() * 4
    }
    pub fn jobs(&self) -> usize {
        self.steps.iter().map(Step::jobs).sum()
    }
}
