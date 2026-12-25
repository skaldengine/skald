use super::{Bound, Hand, carry};
use crate::{
    Attach, Buffer, Image, Use,
    cmd::{ANY, Due, change, everything},
};
use ash::vk::{self, Handle};
use skald_draw::{Go, Pass};
use std::{
    cell::{Cell, RefCell},
    sync::atomic::AtomicU32,
};

#[derive(Clone, PartialEq, Debug)]
pub enum Line {
    Barrier(String),
    Block(Vec<u8>),
    Work(String),
}

#[derive(Default)]
pub struct Tape {
    due: RefCell<Due>,
    lines: RefCell<Vec<Line>>,
    made: Cell<u64>,
}
impl Tape {
    pub fn run<V: bytemuck::NoUninit>(&self, pass: &Pass, bound: &Bound, jobs: &[(Go, V)]) {
        carry::out(self, pass, Self::pipe, bound, jobs);
    }
    pub fn pipe(job: usize) -> vk::Pipeline {
        vk::Pipeline::from_raw(job as u64 + 1)
    }
    pub fn end(&self) -> Vec<Line> {
        self.settle();
        self.lines.take()
    }
    pub fn image(&self, format: vk::Format, size: [u32; 2]) -> Image {
        let n = self.number();
        let depth = format == vk::Format::D32_SFLOAT;
        Image {
            raw: vk::Image::from_raw(n),
            view: vk::ImageView::from_raw(n),
            mip_views: vec![],
            format,
            size: [size[0], size[1], 1],
            mips: 1,
            aspect: if depth { vk::ImageAspectFlags::DEPTH } else { vk::ImageAspectFlags::COLOR },
            tex: n as u32,
            rw: vec![n as u32 + 1000],
            state: AtomicU32::new(Use::Undefined as u32),
            alloc: None,
            bin: Default::default(),
        }
    }
    pub fn buffer(&self, size: u64) -> Buffer {
        let n = self.number();
        Buffer { raw: vk::Buffer::from_raw(n), addr: n << 32, size, alloc: None, bin: Default::default() }
    }
    fn number(&self) -> u64 {
        self.made.set(self.made.get() + 1);
        self.made.get()
    }
    fn settle(&self) {
        let due = self.due.take();
        if !due.images.is_empty() || due.memory.is_some() {
            self.add(Line::Barrier(format!("{:#?} {:#?}", due.memory, due.images)));
        }
    }
    fn add(&self, line: Line) {
        self.lines.borrow_mut().push(line);
    }
    fn work(&self, what: String) {
        self.settle();
        self.add(Line::Work(what));
    }
}
impl Hand for Tape {
    fn using(&self, img: &Image, to: Use) {
        if let Some(b) = change(img, to, ANY) {
            self.due.borrow_mut().add(b);
        }
    }
    fn barrier(&self) {
        self.due.borrow_mut().memory = Some(everything(false));
    }
    fn compute(&self, pipe: vk::Pipeline, block: &[u8], groups: [u32; 3]) {
        self.add(Line::Block(block.to_vec()));
        self.work(format!("compute {pipe:?} {groups:?}"));
    }
    fn compute_counted(&self, pipe: vk::Pipeline, block: &[u8], count: &Buffer, offset: u64) {
        self.add(Line::Block(block.to_vec()));
        self.work(format!("compute {pipe:?} counted by {:?} at {offset}", count.raw));
    }
    fn render(&self, colors: &[Attach], depth: Option<Attach>, draws: impl FnOnce(&Self)) {
        let mut what = "render".to_string();
        for c in colors {
            self.using(c.img, Use::Color);
            what += &format!(" {:?} clear {:?}", c.img.raw, c.clear);
        }
        if let Some(d) = depth {
            self.using(d.img, Use::Depth);
            what += &format!(" depth {:?} clear {:?}", d.img.raw, d.clear);
        }
        self.work(what);
        draws(self);
        self.add(Line::Work("end".into()));
    }
    fn bind(&self, pipe: vk::Pipeline, block: &[u8]) {
        self.add(Line::Block(block.to_vec()));
        self.add(Line::Work(format!("bind {pipe:?}")));
    }
    fn draw(&self, corners: u32, copies: u32) {
        self.add(Line::Work(format!("draw {corners} {copies}")));
    }
    fn draw_counted(&self, count: &Buffer, offset: u64) {
        self.add(Line::Work(format!("draw counted by {:?} at {offset}", count.raw)));
    }
}
