use super::{Pipelines, build::Built, crew::Crew, make::Maker};
use crate::{LOAD, load::expected};
use anyhow::{Result, anyhow};
use ash::vk;
use std::{
    collections::{BTreeSet, HashMap},
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};

struct Todo {
    at: usize,
    print: u64,
    seconds: f32,
}
type Done = (usize, u64, Result<Built>);

fn share_out<T: Send>(
    crew: &Crew,
    hands: usize,
    all: &[Todo],
    one: impl Fn(&Todo) -> Option<T> + Sync,
) -> Result<Vec<T>> {
    let next = AtomicUsize::new(0);
    let hand = || {
        let mut mine = vec![];
        while let Some(_turn) = crew.turn()
            && let Some(t) = all.get(next.fetch_add(1, Ordering::Relaxed))
        {
            mine.extend(one(t));
        }
        mine
    };
    std::thread::scope(|s| {
        let named = || std::thread::Builder::new().name("shader".into()).stack_size(8 << 20);
        let begun: Vec<_> = (0..hands).map(|_| named().spawn_scoped(s, hand)).collect::<Result<_, _>>()?;
        let ended = begun.into_iter().map(|h| h.join().map_err(|_| anyhow!("translating a shader crashed")));
        Ok(ended.collect::<Result<Vec<_>>>()?.into_iter().flatten().collect())
    })
}

impl Pipelines {
    fn todo(&self, hashes: &mut HashMap<String, u64>) -> Result<(Vec<Todo>, bool)> {
        let (make, descs) = (&self.make, &self.descs);
        let mut todo = vec![];
        for (i, d) in descs.iter().enumerate() {
            if self.asleep.contains(&i) || make.paths.gone(d.file) {
                continue;
            }
            let all = make.print(d, hashes)?;
            if self.raw[i].0 != all {
                todo.push((i, all));
            }
        }
        let sizes: Vec<_> = todo.iter().map(|t| make.paths.weight(&descs[t.0], hashes)).collect();
        let sure = sizes.iter().all(Option::is_some);
        let one = |((at, print), size)| Todo { at, print, seconds: expected(descs[at].name, size) };
        let mut todo: Vec<_> = todo.into_iter().zip(sizes).map(one).collect();
        todo.sort_by(|a, b| b.seconds.total_cmp(&a.seconds));
        Ok((todo, sure))
    }
    pub fn refresh(&mut self) -> Result<Vec<&'static str>> {
        let begin = Instant::now();
        let mut hashes = HashMap::new();
        let (mut todo, sure) = self.todo(&mut hashes)?;
        let mut done: Vec<Done> = vec![];
        todo.retain(|t| {
            let Some(b) = self.stored(t.at, t.print) else { return true };
            done.push((t.at, t.print, Ok(b)));
            false
        });
        let (make, descs, crew): (&Maker, _, _) = (&self.make, &self.descs, &self.crew);
        let most = if make.care.all { 1 } else { rayon::current_num_threads() };
        let first = !todo.is_empty() && make.cache.is_new();
        let seconds = todo.iter().map(|t| t.seconds).collect();
        LOAD.begin_shaders(seconds, crew.hands(most).min(todo.len()), sure, first);
        crew.expect(todo.iter().map(|t| descs[t.at].name));
        if !first {
            let known = |t: &Todo| {
                let b = make.known(&descs[t.at], &hashes).transpose()?;
                LOAD.found(t.seconds);
                crew.done(descs[t.at].name);
                Some((t.at, t.print, b))
            };
            let found = share_out(&Crew::default(), most.min(todo.len()), &todo, known)?;
            let there: BTreeSet<_> = found.iter().map(|d| d.0).collect();
            todo.retain(|t| !there.contains(&t.at));
            done.extend(found);
        }
        let one = |t: &Todo| {
            let built = LOAD.shader(t.seconds, || make.build(&descs[t.at], &hashes));
            crew.done(descs[t.at].name);
            Some((t.at, t.print, built))
        };
        done.extend(share_out(crew, most.min(todo.len()), &todo, one)?);
        done.sort_by_key(|d| d.0);
        let mut errs = BTreeSet::new();
        let mut names = vec![];
        for (i, h, r) in done {
            match r {
                Ok(built) => {
                    self.put(i, h, built);
                    names.push(self.descs[i].name);
                }
                Err(e) => {
                    errs.insert(format!("{e:#}"));
                }
            }
        }
        if !names.is_empty() {
            crate::mark("building pipelines", names.join(", "), begin, 0);
            self.make.cache.keep();
        }
        if errs.is_empty() { Ok(names) } else { Err(anyhow!(errs.into_iter().collect::<Vec<_>>().join("\n"))) }
    }
    pub(super) fn put(&mut self, i: usize, print: u64, built: Built) {
        let p = match built {
            Built::Plain(p) => p,
            Built::Skipped => vk::Pipeline::null(),
            Built::Rays(r) => {
                let raw = r.raw;
                if let Some(old) = self.rays.insert(i, r) {
                    self.make.gpu.destroy_buffer(old.table);
                }
                raw
            }
        };
        let old = std::mem::replace(&mut self.raw[i], (print, p)).1;
        if old != vk::Pipeline::null() {
            self.make.gpu.destroy_pipeline(old);
        }
        self.make.gpu.name_pipe(p, self.descs[i].name);
    }
}
