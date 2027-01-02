use crate::{editor::Editor, toast::Tone};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use skald_edit::{PlayChange, Played};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

const CALM: Duration = Duration::from_millis(150);
const WRITE: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Changes {
    played: Option<Played>,
    ticked: Vec<bool>,
    spread: Vec<bool>,
    base: u64,
    kept: Option<u64>,
    closed: Option<u64>,
    live: Vec<PlayChange>,
    clean: bool,
    seen: Option<(u64, Instant)>,
    written: Option<(u64, Instant)>,
    pub(super) lost: bool,
}
impl Changes {
    pub(super) fn list(&self, plays: bool) -> &[PlayChange] {
        if plays { &self.live } else { self.played.as_ref().map(|p| p.changes.as_slice()).unwrap_or_default() }
    }
    pub(super) fn is_spread(&self, nr: usize) -> bool {
        self.spread.get(nr).is_some_and(|on| *on)
    }
    pub(super) fn reopen(&mut self) {
        self.closed = None;
    }
}

impl Editor {
    fn changes_file(&self) -> PathBuf {
        self.dir().join(if self.tabs.apart { "played_script.json" } else { "played.json" })
    }
    fn lost_changes(&self) -> PathBuf {
        self.dir().join("played_lost.json")
    }
    pub fn begin_changes(&mut self) {
        if let Err(e) = self.docs.keep_now() {
            log::warn!("{e:#}");
        }
        self.docs.p.begin_trial();
        self.play.changes = Changes { lost: self.play.changes.lost, ..Default::default() };
    }
    pub fn end_changes(&mut self, played: Option<Played>) {
        drop(std::fs::remove_file(self.changes_file()));
        self.play.changes = Changes { lost: self.play.changes.lost, ..Default::default() };
        if let Some(played) = played.filter(|p| !p.changes.is_empty()) {
            let always = self.prefs.play_keep;
            let free = |l: &PlayChange| l.meanwhile.is_none() && (always || !self.prefs.play_tick_none);
            let ticked: Vec<bool> = played.changes.iter().map(free).collect();
            let clear = played.changes.iter().all(|l| l.meanwhile.is_none());
            (self.play.changes.base, self.play.changes.played) = (self.docs.p.step_id(), Some(played));
            self.play.changes.clean = !self.docs.p.is_dirty();
            self.tick(ticked);
            if always && clear && self.ticked().is_some_and(|t| t.contains(&true)) {
                self.keep_changes();
            } else if !clear {
                self.show.push("changes".into());
            }
        }
        if let Some(then) = self.play.leave.take() {
            self.leave_for(then);
        }
    }
    pub(crate) fn has_played(&self) -> bool {
        self.ticked().is_some()
    }
    pub(crate) fn was_saved_before_play(&self) -> bool {
        self.play.changes.clean
    }
    pub(crate) fn told_changes(&mut self) -> Value {
        self.watch_changes();
        let (plays, ticked) = (self.play.on(), self.ticked());
        if !plays && ticked.is_none() {
            return json!([]);
        }
        let one = |(nr, l): (usize, &PlayChange)| {
            let mut row = json!({"nr": nr + 1, "file": l.file, "object": l.name, "what": l.what});
            row["old"] = l.old.clone();
            row["new"] = l.new.clone();
            if let Some(other) = &l.meanwhile {
                row["meanwhile"] = json!(super::told::meanwhile(l, other));
            }
            row
        };
        self.play.changes.list(plays).iter().enumerate().map(one).collect()
    }
    pub(crate) fn keep_those(&mut self, on: Vec<bool>) -> Result<()> {
        self.tick(on);
        ensure!(
            self.play.changes.kept.is_some(),
            "this cannot be kept, somebody changed the same meanwhile. 'skald editor changes' shows where"
        );
        self.keep_changes();
        Ok(())
    }
    pub(super) fn ticked(&self) -> Option<Vec<bool>> {
        let (c, now) = (&self.play.changes, self.docs.p.step_id());
        let played = c.played.as_ref()?;
        if self.play.on() || c.closed == Some(now) {
            return None;
        }
        if c.kept == Some(now) {
            return Some(c.ticked.clone());
        }
        (now == c.base).then(|| vec![false; played.changes.len()])
    }
    pub(super) fn is_closed(&self) -> bool {
        let c = &self.play.changes;
        !self.play.on() && c.played.is_some() && c.closed == Some(self.docs.p.step_id())
    }
    pub(super) fn spread(&mut self, nr: usize) {
        let Some(mut ticked) = self.ticked().filter(|_| !self.docs.p.is_open()) else { return };
        let c = &mut self.play.changes;
        c.spread.resize(ticked.len(), false);
        c.spread[nr] ^= true;
        ticked[nr] = true;
        self.tick(ticked);
    }
    pub(super) fn tick(&mut self, ticked: Vec<bool>) {
        if self.docs.p.is_open() {
            return;
        }
        let Some(played) = self.play.changes.played.take() else { return };
        if self.play.changes.kept == Some(self.docs.p.step_id()) {
            self.docs.p.undo();
        }
        let done = if ticked.contains(&true) {
            self.docs.p.keep_played_spread(&played, &ticked, &self.play.changes.spread).map(drop)
        } else {
            Ok(())
        };
        let now = self.docs.p.step_id();
        let c = &mut self.play.changes;
        c.kept = Some(now).filter(|now| *now != c.base);
        (c.ticked, c.played) = (ticked, Some(played));
        if let Err(e) = done {
            self.toasts.add(Tone::Bad, format!("{e:#}. Take the tick away and keep the others"));
        }
    }
    pub(super) fn keep_changes(&mut self) {
        let Some(ticked) = self.ticked() else { return };
        let count = ticked.iter().filter(|on| **on).count();
        self.play.changes.closed = Some(self.docs.p.step_id());
        let text = if count == 1 { "Kept 1 change".into() } else { format!("Kept {count} changes") };
        self.toasts.add(Tone::Good, text);
    }
    pub(crate) fn discard_changes(&mut self) {
        if self.ticked().is_none() || self.docs.p.is_open() {
            return;
        }
        let c = &mut self.play.changes;
        if self.docs.p.step_id() == c.base {
            c.closed = Some(c.base);
            return self.toasts.add(Tone::Info, "The changes from playing are gone");
        }
        let done = c.played.as_ref().map_or(Ok(()), |played| self.docs.p.drop_played(played));
        match done {
            Ok(()) => self.toasts.add(Tone::Info, "The changes from playing are gone. Undo brings them back"),
            Err(e) => self.toasts.add(Tone::Bad, format!("{e:#}")),
        }
    }
    pub(super) fn watch_changes(&mut self) {
        let now = self.docs.p.revision();
        let c = &mut self.play.changes;
        let due = c.seen.is_none_or(|(at, when)| at != now && when.elapsed() > CALM);
        if self.docs.p.is_trial() && due {
            (c.live, c.seen) = (self.docs.p.trial_changes(), Some((now, Instant::now())));
        }
    }
    pub(super) fn is_behind(&self) -> bool {
        self.docs.p.is_trial() && self.play.changes.seen.is_none_or(|s| s.0 != self.docs.p.revision())
    }
    pub(crate) fn write_changes(&mut self) {
        let now = self.docs.p.revision();
        let due = self.play.changes.written.is_none_or(|(at, when)| at != now && when.elapsed() > WRITE);
        if !self.docs.p.is_trial() || !due {
            return;
        }
        self.play.changes.written = Some((now, Instant::now()));
        if let Err(e) = self.docs.p.write_trial(&self.changes_file()) {
            log::warn!("What was changed while playing could not be backed up: {e:#}");
        }
    }
    pub(crate) fn offer_changes(&mut self) {
        let (now, lost) = (self.changes_file(), self.lost_changes());
        if now.is_file()
            && let Err(e) = std::fs::rename(&now, &lost)
        {
            log::warn!("{} cannot be set aside: {e}", now.display());
        }
        self.play.changes.lost = lost.is_file();
        if self.play.changes.lost {
            self.show.push("changes".into());
        }
    }
    pub(super) fn bring_changes(&mut self) {
        match self.docs.p.read_trial(&self.lost_changes()) {
            Ok((played, missed)) => {
                for m in &missed {
                    self.toasts.add(Tone::Bad, format!("Not brought back: {m}"));
                }
                if missed.is_empty() {
                    self.forget_changes_of_before();
                }
                self.end_changes(Some(played));
            }
            Err(e) => self.toasts.add(Tone::Bad, format!("{e:#}")),
        }
    }
    pub(super) fn forget_changes_of_before(&mut self) {
        drop(std::fs::remove_file(self.lost_changes()));
        self.play.changes.lost = false;
    }
}
