use super::supply::Job;
use skald_asset::quietly;
use skald_core::assets::Cooker;
use std::thread::JoinHandle;

pub struct Ripen {
    cook: Cooker,
    work: Option<JoinHandle<()>>,
}
impl Ripen {
    pub fn new(cook: &Cooker) -> Self {
        Self { cook: cook.clone(), work: None }
    }
    pub fn quick(&self, jobs: Vec<Job>, edge: u32, px: impl Fn(&str) -> u32) -> Vec<Job> {
        let raw = self.cook.unfinished();
        let one = |j| match j {
            Job::Set(n, _) if raw.contains(&n) => (px(&n) < edge).then_some(Job::Set(n, edge)),
            j => Some(j),
        };
        jobs.into_iter().filter_map(one).collect()
    }
    pub fn go(&mut self) {
        if self.work.as_ref().is_some_and(|w| !w.is_finished()) {
            return;
        }
        let all = self.cook.unfinished();
        if all.is_empty() {
            return;
        }
        let cook = self.cook.clone();
        let work = move || {
            for n in all {
                if let Err(e) = quietly(true, || cook.finish_set(&n)) {
                    log::warn!("Texture {n}: {e:#}");
                }
            }
        };
        self.work = std::thread::Builder::new().name("ripen".into()).spawn(work).ok();
    }
}
