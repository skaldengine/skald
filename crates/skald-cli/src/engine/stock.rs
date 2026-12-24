//! Was auf der Karte liegt: Fehlendes bestellen, Texturen an die Entfernung anpassen, Unnötiges wieder abgeben.
use super::{
    detail::{Detail, Gaze, LEAST, level},
    supply::{Job, Piece, Supply},
};
use anyhow::Result;
use skald_core::{
    assets::{Assets, Needs, is_outlook},
    world::World,
};
use skald_gpu::{Gpu, LOAD};
use skald_render::{MaterialDesc, Renderer, TexSet};
use skald_work::part;
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
    time::{Duration, Instant},
};

/// Ab diesem Anteil geht, was keine Szene mehr braucht
const ROOMY: f32 = 0.6;
/// In so vielen Bildern werden alle Dinge einmal angesehen
const ROUND: usize = 12;
/// Kante, mit der beim Start alles beginnt, noch bevor feststeht, was zu sehen ist
const FIRST: u32 = 512;
/// Und so grob bleibt, was an keinem Ding hängt, etwa an Teilchen: Wie groß es zu sehen ist, weiß nur sein Shader
const FREE: f32 = 1024.0;
/// So lange bleibt eine feinere Textur, als nötig wäre
const KEEP: Duration = Duration::from_secs(6);

/// Wunsch für einen Satz
struct Want {
    px: f32,
    /// Seitdem reicht auch weniger
    since: Instant,
}
pub struct Stock {
    supply: Supply,
    detail: Detail,
    pub need: Needs,
    next: Needs,
    want: HashMap<String, Want>,
    /// Kleiner als 1, wenn der Speicher nicht für alles Gewünschte reicht
    thrift: f32,
    /// Anteil des Grafikspeichers, den das Spiel nutzt
    pub share: f32,
    /// Materialien der Fernsichten, die das Spiel nicht nennt
    more: Vec<(String, MaterialDesc)>,
    /// Von dem, was die Szene braucht, fehlt noch etwas ganz
    pub short: bool,
}

impl Stock {
    pub fn new(gpu: &Arc<Gpu>, a: &Assets) -> Result<Self> {
        Ok(Self {
            supply: Supply::new(gpu, &a.cook)?,
            detail: Detail::new(&a.materials()?),
            need: Needs::default(),
            next: Needs::default(),
            want: HashMap::new(),
            thrift: 1.0,
            share: 0.84,
            more: vec![],
            short: true,
        })
    }
    pub fn set_materials(&mut self, m: &[(String, MaterialDesc)]) {
        self.detail = Detail::new(m);
        self.detail.learn(&self.more);
    }
    /// Materialien neuer Fernsichten: Auch der Renderer muss sie kennen, bevor ihr Netz eintrifft
    pub fn learn(&mut self, a: &Assets) -> Vec<(String, MaterialDesc)> {
        let all: BTreeSet<_> = self.need.models.union(&self.next.models).filter(|n| is_outlook(n)).collect();
        let new = a.outlook_materials(all.into_iter().filter(|n| self.more.iter().all(|m| m.0 != **n)));
        self.detail.learn(&new);
        self.more.extend(new.iter().cloned());
        new
    }
    /// Das Spiel läuft: nur noch ein Thread, und er wartet zwischen zwei Stücken ein Bild ab
    pub fn calm(&self, on: bool) {
        self.supply.calm(on);
    }
    /// `need` gehört jetzt auf die Karte, `next` schon einmal, sobald sonst nichts fehlt
    pub fn enter(&mut self, need: Needs, next: Needs) {
        (self.need, self.next) = (need, next);
        self.short = true;
    }
    /// Fehlt ein Modell oder eine Textur ganz?
    pub fn lacks(&self, r: &Renderer) -> bool {
        !self.meshes(r, &self.need).is_empty() || !self.sets(r, &self.need).is_empty()
    }

    /// Fehlende Netze, dann Texturen in der Größe, die dieser Blick braucht. `true`, wenn alles da ist.
    /// Höchstens so lange warten.
    pub fn fill(&mut self, r: &mut Renderer, w: &World, g: &Gaze, limit: Duration) -> Result<bool> {
        let t = Instant::now();
        loop {
            let mut jobs = self.meshes(r, &self.need);
            if jobs.is_empty() {
                self.look(r, w, g, 1);
                jobs = self.sets(r, &self.need);
                jobs.extend(self.finer(r));
            }
            if jobs.is_empty() && self.supply.idle() {
                self.short = false;
                return Ok(true);
            }
            self.supply.wish(jobs, r.res.names());
            let Some(rest) = limit.checked_sub(t.elapsed()) else { return Ok(false) };
            self.receive(r, rest.min(Duration::from_millis(200)), 64)?;
        }
    }
    /// Nahtloser Wechsel: Was jetzt noch fehlt, muss sofort her, sonst klaffen Löcher. Feiner wird es danach.
    pub fn fill_missing(&mut self, r: &mut Renderer) -> Result<()> {
        let list = |s: &Self, r: &Renderer| [s.sets(r, &s.need), s.meshes(r, &s.need)].concat();
        let mut jobs = list(self, r);
        if jobs.is_empty() {
            return Ok(());
        }
        log::warn!("The next scene was not ready, {} models and textures are missing", jobs.len());
        self.calm(false);
        while !jobs.is_empty() {
            self.supply.wish(jobs, r.res.names());
            self.receive(r, Duration::from_millis(200), 64)?;
            jobs = list(self, r);
        }
        self.calm(true);
        Ok(())
    }
    /// Anteil dessen, was die Szene braucht und schon da ist
    pub fn share(&self, r: &Renderer) -> f32 {
        let all = self.need.sets.len() + self.need.models.len();
        let open = self.sets(r, &self.need).len() + self.meshes(r, &self.need).len();
        1.0 - open as f32 / all.max(1) as f32
    }
    /// Beim Start, noch vor den Shadern: Texturen brauchen nichts von ihnen. `load_first` nimmt sie entgegen
    pub fn load_ahead(&self) {
        let sets = self.need.sets.iter().map(|n| Job::Set(n.clone(), FIRST)).collect();
        self.supply.wish(sets, Default::default());
    }
    /// Beim Start, während die Welt noch entsteht: Netze und alle Texturen grob. Was näher ist, wird danach feiner
    pub fn load_first(&mut self, r: &mut Renderer) -> Result<()> {
        let mut jobs = self.meshes(r, &self.need);
        let sets = self.sets(r, &self.need).into_iter();
        jobs.extend(sets.map(|j| if let Job::Set(n, _) = j { Job::Set(n, FIRST) } else { j }));
        LOAD.begin(2, jobs.len());
        self.supply.wish(jobs, r.res.names());
        while !self.supply.idle() {
            self.receive(r, Duration::from_millis(200), 64)?;
        }
        Ok(())
    }
    /// Beim Start: Texturen für den ersten Blick, die gröbsten zuerst. Solange anderes `busy` ist, kostet das keine Zeit.
    /// Was `limit` danach noch fehlt, kommt neben dem Spiel
    pub fn load_sets(
        &mut self,
        r: &mut Renderer,
        w: &World,
        g: &Gaze,
        limit: Duration,
        busy: &dyn Fn() -> bool,
    ) -> Result<()> {
        self.look(r, w, g, 1);
        LOAD.begin(3, self.sets(r, &self.need).len() + self.finer(r).len());
        while busy() {
            if self.fill(r, w, g, Duration::from_millis(40))? {
                return Ok(());
            }
        }
        self.fill(r, w, g, limit).map(drop)
    }

    /// Einmal je Bild, neben dem Spiel: Fertiges einhängen, nachsehen, was jetzt fehlt, Überflüssiges abgeben.
    pub fn frame(&mut self, r: &mut Renderer, w: &World, g: &Gaze) -> Result<()> {
        {
            part!("arrivals");
            self.receive(r, Duration::ZERO, 3)?;
        }
        let done = {
            part!("look");
            self.look(r, w, g, ROUND)
        };
        if done {
            part!("wishes");
            let mut jobs = self.sets(r, &self.need);
            jobs.extend(self.meshes(r, &self.need));
            self.short = !jobs.is_empty();
            jobs.extend(self.finer(r));
            jobs.extend(self.sets(r, &self.next));
            jobs.extend(self.meshes(r, &self.next));
            jobs.extend(self.coarser(r));
            self.supply.wish(jobs, r.res.names());
        }
        part!("tidy");
        self.tidy(r);
        Ok(())
    }
    fn receive(&mut self, r: &mut Renderer, wait: Duration, most: usize) -> Result<()> {
        let mut wait = wait;
        for _ in 0..most {
            let Some(p) = self.supply.take(wait) else { break };
            match p? {
                Piece::Set(n, s) => r.res.put_set(&n, s)?,
                Piece::Mesh(n, m) => drop(r.res.put_mesh(&n, *m)),
            }
            LOAD.step();
            wait = Duration::ZERO;
        }
        Ok(())
    }

    /// `true`, wenn der Durchgang fertig ist und neue Wünsche feststehen
    fn look(&mut self, r: &Renderer, w: &World, g: &Gaze, part: usize) -> bool {
        let Some(seen) = self.detail.look(w, &r.res, g, part) else { return false };
        let now = Instant::now();
        for (n, px) in seen {
            let a = self.want.entry(n).or_insert(Want { px, since: now });
            if level(px) >= level(a.px) {
                a.since = now;
            }
            a.px = px;
        }
        self.thrift = self.saving(r);
        true
    }
    fn goal(&self, n: &str) -> u32 {
        self.wish(n, self.thrift)
    }
    /// Kante in Punkten, wenn alles um `k` gröber wird
    fn wish(&self, n: &str, k: f32) -> u32 {
        let rest = if self.detail.knows(n) { LEAST } else { level(FREE * k) };
        self.want.get(n).map_or(rest, |w| level(w.px * k))
    }
    /// Um wie viel gröber alles werden muss, damit es in den Speicher passt
    fn saving(&self, r: &Renderer) -> f32 {
        let (used, total) = r.gpu.memory();
        let have: u64 = r.res.sets.values().map(|s| s.bytes).sum();
        let room = (total as f64 * self.share as f64 - used.saturating_sub(have) as f64).max(256e6);
        let cost = |s: &TexSet, px: u32| s.bytes as f64 * (px.min(s.full) as f64 / s.px.max(1) as f64).powi(2);
        let mut k = 1.0f32;
        while k > 0.05 {
            let sum: f64 = r.res.sets.iter().map(|(n, s)| cost(s, self.wish(n, k))).sum();
            if sum <= room {
                break;
            }
            k *= 0.8;
        }
        k
    }

    fn meshes(&self, r: &Renderer, n: &Needs) -> Vec<Job> {
        n.models.iter().filter(|m| !r.res.mesh_ids.contains_key(*m)).cloned().map(Job::Mesh).collect()
    }
    fn sets(&self, r: &Renderer, n: &Needs) -> Vec<Job> {
        let new = n.sets.iter().filter(|s| !r.res.sets.contains_key(*s));
        new.map(|s| Job::Set(s.clone(), self.goal(s))).collect()
    }
    /// Zu grobe Texturen, die gröbste zuerst
    fn finer(&self, r: &Renderer) -> Vec<Job> {
        let mut v: Vec<_> = self
            .need
            .sets
            .iter()
            .filter_map(|n| Some((n, r.res.sets.get(n)?, self.goal(n))))
            .filter(|(_, s, px)| s.px < *px.min(&s.full))
            .map(|(n, s, px)| (px as f32 / s.px as f32, Job::Set(n.clone(), px)))
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().map(|x| x.1).collect()
    }
    /// Texturen, die schon länger viel feiner sind als nötig
    fn coarser(&self, r: &Renderer) -> Vec<Job> {
        let tight = self.thrift < 1.0;
        let all = r.res.sets.iter().filter_map(|(n, s)| Some((n, s, self.want.get(n)?)));
        all.filter(|(n, s, w)| {
            let px = self.goal(n);
            s.px > px * if tight { 1 } else { 2 } && (tight || w.since.elapsed() > KEEP)
        })
        .map(|(n, _, _)| Job::Set(n.clone(), self.goal(n)))
        .collect()
    }
    /// Was keine Szene mehr braucht, geht Stück für Stück, sobald der Platz knapp wird.
    fn tidy(&mut self, r: &mut Renderer) {
        let (used, total) = r.gpu.memory();
        if (used as f32) < total as f32 * ROOMY {
            return;
        }
        let set = |n: &&String| !self.need.sets.contains(*n) && !self.next.sets.contains(*n);
        let model = |n: &&String| !self.need.models.contains(*n) && !self.next.models.contains(*n);
        if let Some(n) = r.res.sets.keys().find(set).cloned() {
            r.res.drop_set(&n);
        } else if let Some(n) = r.res.mesh_ids.keys().find(model).cloned() {
            r.res.drop_mesh(&n);
        }
    }
}
