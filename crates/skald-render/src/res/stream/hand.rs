use super::rays::RayGpu;
use crate::fields::Field;
use anyhow::{Error, Result, anyhow};
use skald_asset::{Model, PAGE, Replaced};
use skald_gpu::{Buffer, Gpu, Loader};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Condvar, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread::JoinHandle,
};

pub const TRAYS: usize = 192;
const HANDS: usize = 3;
const BATCH: u32 = 80_000;

pub struct PageJob {
    pub page: u32,
    pub order: u32,
    pub model: Arc<Model>,
    pub nr: u32,
}
pub struct PartJob {
    pub mesh: u32,
    pub key: u64,
    pub model: Arc<Model>,
    pub part: u32,
    pub once: bool,
}
pub enum Done {
    Page(u32, u32, Result<usize>),
    Part { mesh: u32, key: u64, part: u32, once: bool, ray: Result<RayGpu> },
    Chunk(Result<Buffer>),
    Field(u64, Result<Buffer>),
}
#[derive(Default)]
struct Desk {
    pages: VecDeque<PageJob>,
    parts: VecDeque<PartJob>,
    fields: Vec<Arc<Field>>,
    chunk: bool,
    trays: Vec<usize>,
    calm: bool,
    stop: bool,
}
type Shared = Arc<(Mutex<Desk>, Condvar)>;

pub struct Hands {
    desk: Shared,
    pub rx: Receiver<Done>,
    all: Vec<JoinHandle<()>>,
    pub staging: Buffer,
}
#[derive(Clone, Copy)]
struct Shelf(*mut u8);
unsafe impl Send for Shelf {}

impl Hands {
    pub fn new(gpu: &Arc<Gpu>) -> Result<Self> {
        let mut staging = gpu.buffer("page trays", (TRAYS * PAGE) as u64, skald_gpu::gpu_location_transit())?;
        let shelf = Shelf(staging.mapped().as_mut_ptr());
        let desk = Shared::default();
        desk.0.lock().unwrap().trays = (0..TRAYS).collect();
        let (tx, rx) = channel();
        let mut all = vec![];
        for k in 0..HANDS {
            let (desk, tx, gpu) = (desk.clone(), tx.clone(), gpu.clone());
            all.push(
                std::thread::Builder::new().name(format!("pages {k}")).spawn(move || pages(desk, tx, gpu, shelf))?,
            );
        }
        let (d, l) = (desk.clone(), Loader::new(gpu)?);
        all.push(std::thread::Builder::new().name("ray parts".into()).spawn(move || parts(d, tx, l))?);
        Ok(Self { desk, rx, all, staging })
    }
    pub fn ask(&self, pages: Vec<PageJob>, parts: Vec<PartJob>, calm: bool) {
        if pages.is_empty() && parts.is_empty() {
            return;
        }
        let mut d = self.desk.0.lock().unwrap();
        d.pages.extend(pages);
        d.parts.extend(parts);
        d.calm = calm;
        self.desk.1.notify_all();
    }
    pub fn backlog(&self) -> (usize, usize) {
        let d = self.desk.0.lock().unwrap();
        (d.pages.len(), d.parts.len())
    }
    pub fn ask_chunk(&self) {
        self.desk.0.lock().unwrap().chunk = true;
        self.desk.1.notify_all();
    }
    pub fn sow(&self, f: Arc<Field>, calm: bool) {
        let mut d = self.desk.0.lock().unwrap();
        d.fields.push(f);
        d.calm = calm;
        self.desk.1.notify_all();
    }
    pub fn give_back(&self, trays: impl IntoIterator<Item = usize>) {
        self.desk.0.lock().unwrap().trays.extend(trays);
        self.desk.1.notify_all();
    }
    pub fn stop(&mut self) {
        self.desk.0.lock().unwrap().stop = true;
        self.desk.1.notify_all();
        self.all.drain(..).for_each(|h| drop(h.join()));
    }
}

fn pages(desk: Shared, tx: Sender<Done>, gpu: Arc<Gpu>, shelf: Shelf) {
    let shelf = { shelf };
    loop {
        let (job, tray) = {
            let mut d = desk.0.lock().unwrap();
            loop {
                if d.stop {
                    return;
                }
                if std::mem::take(&mut d.chunk) {
                    break (None, 0);
                }
                if !d.pages.is_empty()
                    && let Some(t) = d.trays.pop()
                {
                    break (d.pages.pop_front(), t);
                }
                d = desk.1.wait(d).unwrap();
            }
        };
        let done = match job {
            None => Done::Chunk(gpu.gpu_buffer("geometry pages", (super::pages::CHUNK * PAGE) as u64)),
            Some(j) => {
                let r = j.model.page(j.nr as usize).map(|b| {
                    let to = unsafe { std::slice::from_raw_parts_mut(shelf.0.add(tray * PAGE), PAGE) };
                    b.write(to);
                    tray
                });
                if r.is_err() {
                    desk.0.lock().unwrap().trays.push(tray);
                }
                Done::Page(j.page, j.order, r)
            }
        };
        if tx.send(done).is_err() {
            return;
        }
    }
}

fn same(e: &Error) -> Error {
    e.downcast_ref::<Replaced>().map_or_else(|| anyhow!("{e:#}"), |r| r.clone().into())
}
fn parts(desk: Shared, tx: Sender<Done>, mut l: Loader) {
    loop {
        let jobs = {
            let mut d = desk.0.lock().unwrap();
            loop {
                if d.stop {
                    return;
                }
                if let Some(f) = d.fields.pop() {
                    l.calm = d.calm;
                    drop(d);
                    let b = [bytemuck::cast_slice(&f.seeds), bytemuck::cast_slice::<_, u8>(&f.blocks)].concat();
                    let b = l.buffer("field", &b);
                    if tx.send(Done::Field(f.key, b)).is_err() {
                        return;
                    }
                    d = desk.0.lock().unwrap();
                    continue;
                }
                if !d.parts.is_empty() {
                    break;
                }
                d = desk.1.wait(d).unwrap();
            }
            l.calm = d.calm;
            let mut jobs: Vec<PartJob> = vec![];
            let mut tris = 0;
            while let Some(j) = d.parts.front() {
                tris += j.model.parts[j.part as usize].tris;
                if jobs.first().is_some_and(|f| f.key != j.key || f.once != j.once || tris > BATCH) {
                    break;
                }
                jobs.extend(d.parts.pop_front());
            }
            jobs
        };
        let model = jobs[0].model.clone();
        let list: Vec<u32> = jobs.iter().map(|j| j.part).collect();
        let all: Vec<Result<RayGpu>> = match RayGpu::build(&mut l, &model, &list, jobs[0].once) {
            Ok(v) => v.into_iter().map(Ok).collect(),
            Err(e) => jobs.iter().map(|_| Err(same(&e))).collect(),
        };
        for (j, ray) in jobs.into_iter().zip(all) {
            if tx.send(Done::Part { mesh: j.mesh, key: j.key, part: j.part, once: j.once, ray }).is_err() {
                return;
            }
        }
    }
}
