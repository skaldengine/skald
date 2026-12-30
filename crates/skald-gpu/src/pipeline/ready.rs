use super::{PipeDesc, Pipelines, build::Built};
use ash::vk;

pub(super) struct Ready {
    desc: PipeDesc,
    print: u64,
    built: Built,
}

impl Pipelines {
    pub fn store(&mut self, mut made: Self) {
        self.forget();
        for (i, (print, raw)) in std::mem::take(&mut made.raw).into_iter().enumerate() {
            if raw == vk::Pipeline::null() {
                continue;
            }
            let built = made.rays.remove(&i).map_or(Built::Plain(raw), Built::Rays);
            self.ready.push(Ready { desc: made.descs[i].clone(), print, built });
        }
    }
    pub fn prepared(&self) -> impl Iterator<Item = &'static str> {
        self.ready.iter().map(|r| r.desc.name)
    }
    pub(super) fn stored(&mut self, i: usize, print: u64) -> Option<Built> {
        let k = self.ready.iter().position(|r| r.print == print && r.desc == self.descs[i])?;
        Some(self.ready.swap_remove(k).built)
    }
    pub(super) fn forget(&mut self) {
        for r in std::mem::take(&mut self.ready) {
            self.make.free(r.built);
        }
    }
}
