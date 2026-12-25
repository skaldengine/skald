use super::{Coded, Reader};
use anyhow::Result;
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

const AHEAD: usize = 16384;

pub struct Stream {
    rx: Consumer<[f32; 2]>,
    done: Arc<AtomicBool>,
    begun: bool,
}
impl Stream {
    pub fn ready(&mut self) -> bool {
        self.begun |= self.rx.slots() >= AHEAD / 3 || self.done.load(Ordering::Acquire);
        self.begun
    }
    pub fn take(&mut self, out: &mut [[f32; 2]]) -> (usize, bool) {
        let done = self.done.load(Ordering::Acquire);
        let n = self.rx.slots().min(out.len());
        if let Ok(c) = self.rx.read_chunk(n) {
            let (a, b) = c.as_slices();
            out[..a.len()].copy_from_slice(a);
            out[a.len()..n].copy_from_slice(b);
            c.commit_all();
        }
        (n, !done || n == out.len())
    }
}
pub struct Job {
    r: Reader,
    tx: Producer<[f32; 2]>,
    done: Arc<AtomicBool>,
    rest: Vec<[f32; 2]>,
    used: usize,
}
pub fn open(c: &Arc<Coded>, looped: bool, from: usize) -> Result<(Stream, Job)> {
    let mut r = Reader::new(c.clone())?;
    r.looped = looped;
    if from > 0 {
        r.seek(from)?;
    }
    let (tx, rx) = RingBuffer::new(AHEAD);
    let done = Arc::new(AtomicBool::new(false));
    let job = Job { r, tx, done: done.clone(), rest: vec![], used: 0 };
    Ok((Stream { rx, done, begun: false }, job))
}
#[derive(Default)]
pub struct Streams(Vec<Job>);
impl Streams {
    pub fn add(&mut self, j: Job) {
        self.0.push(j);
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn fill(&mut self) {
        self.0.retain_mut(|j| {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| j.fill()));
            r.unwrap_or_else(|_| {
                log::warn!("A sound broke off: its content is damaged");
                false
            })
        });
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Release);
    }
}
impl Job {
    fn fill(&mut self) -> bool {
        while !self.tx.is_abandoned() {
            let part = &self.rest[self.used..];
            let n = part.len().min(self.tx.slots());
            if let Ok(c) = self.tx.write_chunk_uninit(n) {
                self.used += c.fill_from_iter(part[..n].iter().copied());
            }
            if self.used < self.rest.len() {
                return true;
            }
            self.used = 0;
            self.rest.clear();
            match self.r.more(&mut self.rest) {
                Ok(go_on) if go_on || !self.rest.is_empty() => {}
                Ok(_) => break,
                Err(e) => {
                    log::warn!("A sound broke off: {e:#}");
                    break;
                }
            }
        }
        false
    }
}
