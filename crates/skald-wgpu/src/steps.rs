use crate::{
    Buffer, Card, Frame, Image, Shaders, formats,
    frame::{Count, Line, Order},
    pipes::{self, BUFFERS, Pipe, is_own},
};
use anyhow::Result;
use bytemuck::NoUninit;
use skald_draw::{BLOCK, Counted, Does, Draw, Go, Pass, Slot, Step};
use std::{cell::RefCell, collections::HashMap};
use wgpu::{BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindingResource};

const KEEP: usize = 64;

#[derive(Clone, Copy)]
pub enum Bind<'a> {
    At(u64),
    Whole(&'a Buffer),
}
impl From<u64> for Bind<'_> {
    fn from(at: u64) -> Self {
        Self::At(at)
    }
}
impl<'a> From<&'a Buffer> for Bind<'a> {
    fn from(b: &'a Buffer) -> Self {
        Self::Whole(b)
    }
}

pub struct Bound<'a> {
    pub buffers: &'a [Bind<'a>],
    pub images: &'a [&'a Image],
}
impl<'a> Bound<'a> {
    fn image(&self, slot: Slot) -> &'a Image {
        match slot {
            Slot::Image(i) => self.images[i],
            Slot::Buffer(i) => unreachable!("buffer {i} is not an image"),
        }
    }
    fn whole(&self, i: usize) -> &'a Buffer {
        match self.buffers[i] {
            Bind::Whole(b) => b,
            Bind::At(_) => panic!("A step writes buffer {i} or takes its count from it. Bind it as a whole buffer."),
        }
    }
    fn count(&self, c: &Counted) -> Count {
        let Slot::Buffer(i) = c.buffer else { unreachable!("an image counts nothing") };
        Count::From(self.whole(i).raw.clone(), c.offset)
    }
}

pub struct Stroke<'a, V> {
    pub draw: usize,
    pub go: Go,
    pub values: V,
    pub sheets: Vec<&'a Image>,
}

struct Part {
    layout: BindGroupLayout,
    pipes: Vec<Pipe>,
    groups: RefCell<HashMap<Vec<u64>, BindGroup>>,
}
pub struct Steps {
    pass: Pass,
    parts: Vec<Part>,
}
impl Steps {
    pub fn new(card: &Card, shaders: &Shaders, pass: Pass) -> Result<Self> {
        let part = |step: &Step| {
            let layout = pipes::layout(&card.device, &pass, step);
            let pipes = pipes::pipes(card, shaders, &pass, step, &layout)?;
            Ok(Part { layout, pipes, groups: Default::default() })
        };
        let parts = pass.steps.iter().map(part).collect::<Result<_>>()?;
        Ok(Self { pass, parts })
    }
    pub fn record<V: NoUninit>(&self, f: &mut Frame, bound: &Bound, jobs: &[(Go, V)]) {
        assert_eq!(jobs.len(), self.pass.jobs(), "the pass '{}' takes another number of jobs", self.pass.name);
        let mut at = 0;
        for (n, step) in self.pass.steps.iter().enumerate() {
            let mine = &jobs[at..at + step.jobs()];
            at += step.jobs();
            if mine.iter().all(|j| j.0 == Go::Skip) {
                continue;
            }
            match &step.does {
                Does::Compute { group, counted, .. } => self.compute(f, n, bound, (*group, counted), &mine[0]),
                Does::Raster { .. } => {
                    let stroke = |(draw, (go, values)): (usize, &(Go, V))| Stroke {
                        draw,
                        go: *go,
                        values: *values,
                        sheets: vec![],
                    };
                    self.paint(f, n, bound, true, &mine.iter().enumerate().map(stroke).collect::<Vec<_>>());
                }
            }
        }
    }
    fn compute<V: NoUninit>(
        &self,
        f: &mut Frame,
        n: usize,
        bound: &Bound,
        (group, counted): ([u32; 3], &Option<Counted>),
        (go, values): &(Go, V),
    ) {
        let count = match (go, counted) {
            (Go::Over(points), None) => Count::Groups([0, 1, 2].map(|i| points[i].div_ceil(group[i]))),
            (Go::Counted, Some(c)) => bound.count(c),
            _ => self.wrong(self.pass.steps[n].name(), *go),
        };
        let Pipe::Compute(pipe) = &self.parts[n].pipes[0] else { return };
        let (own, block) = (self.own(f.card, n, bound), self.block(f, bound, values));
        f.order(Order::Compute { pipe: pipe.clone(), own, block, count });
    }
    pub fn paint<V: NoUninit>(&self, f: &mut Frame, n: usize, bound: &Bound, fresh: bool, strokes: &[Stroke<V>]) {
        let Does::Raster { targets, depth, draws } = &self.pass.steps[n].does else { return };
        let own = self.own(f.card, n, bound);
        let mut lines = vec![];
        for s in strokes {
            let draw: &Draw = &draws[s.draw];
            let count = match (s.go, &draw.counted) {
                (Go::Skip, _) => continue,
                (Go::Draw { corners, copies }, None) if corners == 0 || copies == 0 => continue,
                (Go::Draw { corners, copies }, None) => Count::Corners(corners, copies),
                (Go::Counted, Some(c)) => bound.count(c),
                (go, _) => self.wrong(draw.name, go),
            };
            assert_eq!(s.sheets.len(), draw.sheets as usize, "'{}' takes another number of sheets", draw.name);
            let Pipe::Draw(pipe) = &self.parts[n].pipes[s.draw] else { continue };
            let sheets = (!s.sheets.is_empty()).then(|| f.card.page(&s.sheets));
            let block = self.block(f, bound, &s.values);
            lines.push(Line { pipe: pipe.clone(), own: own.clone(), sheets, block, count });
        }
        let view = |slot| bound.image(slot).view.clone();
        let colors = targets.iter().map(|t| (view(t.image), t.clear.filter(|_| fresh))).collect();
        let depth = depth.map(|d| (view(d.image), d.clear.filter(|_| fresh)));
        f.order(Order::Draw { colors, depth, lines });
    }
    fn block<V: NoUninit>(&self, f: &mut Frame, bound: &Bound, values: &V) -> u32 {
        let values = bytemuck::bytes_of(values);
        assert_eq!(values.len(), self.pass.values, "the pass '{}' takes other values", self.pass.name);
        let mut block = [0; BLOCK];
        for (to, buffer) in block.chunks_exact_mut(8).zip(bound.buffers) {
            if let Bind::At(at) = buffer {
                to.copy_from_slice(&at.to_le_bytes());
            }
        }
        let from = bound.buffers.len() * 8;
        block[from..from + values.len()].copy_from_slice(values);
        f.block(&block)
    }
    fn own(&self, card: &Card, n: usize, bound: &Bound) -> BindGroup {
        let (pass, step, part) = (&self.pass, &self.pass.steps[n], &self.parts[n]);
        let given = (bound.buffers.len(), bound.images.len());
        assert_eq!(given, (pass.buffers.len(), pass.images.len()), "the pass '{}' takes others", pass.name);
        for &i in pass.changes() {
            let (image, (name, format)) = (bound.images[i], &pass.images[i]);
            assert_eq!(image.format, formats::raw(*format), "the image '{name}' of the pass '{}'", pass.name);
        }
        let used = |slot: &Slot| match *slot {
            Slot::Image(i) => {
                let image = bound.images[i];
                Some((image.id, i as u32, BindingResource::TextureView(&image.view)))
            }
            Slot::Buffer(i) if is_own(pass, i) => {
                let buffer = bound.whole(i);
                Some((buffer.id, BUFFERS + i as u32, buffer.raw.as_entire_binding()))
            }
            Slot::Buffer(_) => None,
        };
        let used: Vec<_> = step.reads.iter().chain(&step.writes).filter_map(used).collect();
        let mut groups = part.groups.borrow_mut();
        if groups.len() > KEEP {
            groups.clear();
        }
        let key = used.iter().map(|u| u.0).collect();
        let make = || {
            let entry = |(_, binding, resource)| BindGroupEntry { binding, resource };
            let entries: Vec<_> = used.into_iter().map(entry).collect();
            let desc = BindGroupDescriptor { label: Some(step.name()), layout: &part.layout, entries: &entries };
            card.device.create_bind_group(&desc)
        };
        groups.entry(key).or_insert_with(make).clone()
    }
    fn wrong(&self, step: &str, go: Go) -> ! {
        panic!("The step '{step}' of the pass '{}' cannot be started with {go:?}.", self.pass.name)
    }
}
