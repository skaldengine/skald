use anyhow::Result;
use egui::Context;
use skald_start::KINDS;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, OnceLock},
    thread::Builder,
};

pub type Look = fn(bool) -> Result<(Vec<Example>, Vec<String>)>;
pub type Fetch = fn(&Path, &str, &str, &dyn Fn(&str)) -> Result<PathBuf>;

pub struct Online {
    pub look: Look,
    pub fetch: Fetch,
}
pub static ONLINE: OnceLock<Online> = OnceLock::new();

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Example {
    pub name: String,
    pub title: String,
    pub about: String,
    pub picture: Option<PathBuf>,
    pub why_not: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub all: Vec<Example>,
    pub wrong: Option<String>,
    pub busy: bool,
}
#[derive(Default)]
pub struct Examples {
    begun: bool,
    seen: Arc<Mutex<Seen>>,
}

impl Examples {
    pub fn seen(&mut self, ctx: &Context) -> Seen {
        if let Some(online) = ONLINE.get().filter(|_| !self.begun) {
            self.begin(ctx, online.look);
        }
        lock(&self.seen).clone()
    }
    pub fn again(&mut self) {
        (self.begun, self.seen) = (false, Arc::default());
    }
    fn begin(&mut self, ctx: &Context, look: Look) {
        self.begun = true;
        lock(&self.seen).busy = true;
        let (seen, ctx) = (self.seen.clone(), ctx.clone());
        let work = move || {
            for pictures in [false, true] {
                let found = look(pictures);
                let mut seen = lock(&seen);
                take(&mut seen, found, pictures);
                let done = seen.wrong.is_some() || seen.all.is_empty();
                drop(seen);
                ctx.request_repaint();
                if done {
                    break;
                }
            }
            lock(&seen).busy = false;
            ctx.request_repaint();
        };
        if let Err(e) = Builder::new().name("examples".into()).spawn(work) {
            *lock(&self.seen) = Seen { wrong: Some(e.to_string()), ..Seen::default() };
        }
    }
}
fn lock(seen: &Mutex<Seen>) -> MutexGuard<'_, Seen> {
    seen.lock().unwrap_or_else(|e| e.into_inner())
}
fn take(seen: &mut Seen, found: Result<(Vec<Example>, Vec<String>)>, pictures: bool) {
    match found {
        Ok((all, warnings)) => {
            warnings.iter().filter(|_| !pictures).for_each(|w| log::warn!("{w}"));
            seen.all = all.into_iter().filter(|e| KINDS.iter().all(|k| k.name != e.name)).collect();
        }
        Err(e) if pictures => log::warn!("The pictures of the examples did not come: {e:#}"),
        Err(e) => seen.wrong = Some(format!("{e:#}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn garden(pictures: bool) -> Example {
        let picture = pictures.then(|| PathBuf::from("garden.jpg"));
        Example { name: "garden".into(), title: "Garden".into(), picture, ..Example::default() }
    }
    fn wait(look: Look) -> Seen {
        let mut all = Examples::default();
        all.begin(&Context::default(), look);
        while lock(&all.seen).busy {
            std::thread::yield_now();
        }
        lock(&all.seen).clone()
    }
    #[test]
    fn examples_come_with_their_pictures_or_say_why_not() {
        let empty = Example { name: "empty".into(), ..Example::default() };
        let mut seen = Seen::default();
        take(&mut seen, Ok((vec![garden(false), empty], vec![])), false);
        assert_eq!(seen.all, [garden(false)]);
        take(&mut seen, Err(anyhow::anyhow!("no picture")), true);
        assert_eq!((seen.all, seen.wrong), (vec![garden(false)], None));
        assert_eq!(wait(|pictures| Ok((vec![garden(pictures)], vec![]))).all, [garden(true)]);
        let seen = wait(|_| anyhow::bail!("no connection"));
        assert_eq!((seen.all.len(), seen.wrong.as_deref()), (0, Some("no connection")));
    }
}
