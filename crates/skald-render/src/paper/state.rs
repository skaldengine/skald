use super::{
    reach::{Shader, Store},
    strict::{Look, Surface},
};
use skald_gpu::{Gpu, vk};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    sync::{
        Arc, LazyLock, Mutex, MutexGuard, PoisonError, Weak,
        atomic::{AtomicU64, Ordering},
    },
};

pub(super) const MARK: char = '\u{1}';

#[derive(Clone)]
pub(super) enum Line {
    Begin(u32),
    End,
    Work { text: String, more: String },
    Fine(String),
}
impl Line {
    pub fn new(text: impl Into<String>, more: impl Into<String>) -> Self {
        Self::Work { text: text.into(), more: more.into() }
    }
    pub fn fine(self) -> Self {
        match self {
            Self::Work { text, more } => Self::Fine(text + &more),
            other => other,
        }
    }
}

pub(super) struct Picture {
    pub name: String,
    pub size: u64,
    pub both: bool,
    pub usage: vk::ImageUsageFlags,
    pub edge: [u32; 2],
    pub layouts: Vec<vk::ImageLayout>,
}
pub(super) struct Room {
    pub size: u64,
    pub addr: u64,
}
pub(super) struct Block {
    pub at: usize,
    pub size: usize,
    pub base: u64,
    pub kind: u32,
}
#[derive(Default)]
pub(super) struct Commands {
    pub pipe: String,
    pub bound: u64,
    pub open: Option<Surface>,
    pub push: String,
    pub pushed: Vec<u8>,
    pub lines: Vec<Line>,
}
#[derive(Default)]
pub(super) struct Frame {
    pub lines: Vec<Line>,
    pub scopes: HashMap<u32, String>,
}

#[derive(Default)]
pub(super) struct State {
    pub weak: bool,
    pub quiet: bool,
    pub intel: bool,
    pub gpu: Weak<Gpu>,
    pub device: u64,
    pub numbers: HashMap<String, u32>,
    pub images: HashMap<u64, Picture>,
    pub views: HashMap<u64, Look>,
    pub modules: HashMap<u64, String>,
    pub pipes: HashMap<u64, String>,
    pub buffers: HashMap<u64, Room>,
    pub blocks: HashMap<u64, Block>,
    pub sizes: HashMap<u64, bool>,
    pub commands: HashMap<u64, Commands>,
    pub accels: HashMap<u64, u32>,
    pub frames: Vec<Frame>,
    pub surfaces: HashMap<u64, Surface>,
    pub used: HashSet<u64>,
    pub faults: Vec<String>,
    pub shown: HashMap<(u32, u32), (u64, vk::ImageLayout)>,
    pub dead: HashSet<u64>,
    pub read: HashMap<u64, Arc<Shader>>,
    pub shaders: HashMap<u64, Vec<Arc<Shader>>>,
    pub tried: usize,
    pub given: usize,
    pub offered: Vec<u32>,
    pub finished: Vec<u32>,
    pub store: Store,
    pub spots: BTreeMap<u64, u64>,
    pub dies: Option<&'static str>,
    pub slow: BTreeSet<String>,
    pub held: Option<&'static str>,
    pub holds: usize,
}
impl State {
    pub fn number(&mut self, kind: &str) -> u32 {
        let n = self.numbers.entry(kind.into()).or_default();
        *n += 1;
        *n
    }
    pub fn is_of_before(&self, d: vk::Device) -> bool {
        !self.quiet && self.device != raw(d)
    }
    pub fn forget(&mut self, id: u64) {
        self.images.remove(&id);
        self.views.remove(&id);
        self.modules.remove(&id);
        self.read.remove(&id);
        self.shaders.remove(&id);
        self.pipes.remove(&id);
        self.surfaces.remove(&id);
        self.buffers.remove(&id);
        self.sizes.remove(&id);
        self.accels.remove(&id);
    }
    pub fn image(&self, i: vk::Image) -> &str {
        self.images.get(&raw(i)).map_or("an unknown image", |p| &p.name)
    }
    pub fn view(&self, v: vk::ImageView) -> &str {
        self.views.get(&raw(v)).map_or("nothing", |v| &v.name)
    }
    pub fn place(&self, b: vk::Buffer, at: u64) -> String {
        self.buffers.get(&raw(b)).map_or("an unknown buffer".into(), |r| format!("{:x}", r.addr + at))
    }
    pub fn begin(&mut self, before: Vec<(String, f32)>) {
        if let Some(f) = self.frames.len().checked_sub(2).map(|k| &mut self.frames[k]) {
            f.scopes = before.into_iter().map(|(n, ms)| (query(ms), n)).collect();
        }
        self.frames.push(Frame::default());
    }
}

fn query(ms: f32) -> u32 {
    ((ms as f64 * 1e6 - 1.0) / 2.0).round() as u32
}
pub(super) fn stamp(query: u32) -> u64 {
    (query as u64).pow(2)
}

pub(super) fn raw(h: impl vk::Handle) -> u64 {
    h.as_raw()
}
pub(super) fn fresh() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
pub(super) fn state() -> MutexGuard<'static, State> {
    static STATE: LazyLock<Mutex<State>> = LazyLock::new(Default::default);
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn a_duration_leads_back_to_its_query() {
    for q in 0..256 {
        let ms = ((stamp(q + 1) - stamp(q)) as f64 * 1e-6) as f32;
        assert_eq!(query(ms), q);
    }
}
