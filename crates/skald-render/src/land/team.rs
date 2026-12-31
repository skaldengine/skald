use anyhow::Result;
use skald_asset::give_way;
use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread::{Builder, JoinHandle},
};

#[derive(Default)]
pub struct Team(Mutex<Vec<JoinHandle<()>>>);
pub struct Hurry(Arc<Team>);

impl Team {
    fn all(&self) -> MutexGuard<'_, Vec<JoinHandle<()>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    pub fn add(&self, name: String, work: impl FnOnce() + Send + 'static) -> Result<()> {
        let t = Builder::new().name(name).spawn(work)?;
        give_way(&t, true);
        self.all().push(t);
        Ok(())
    }
    pub fn len(&self) -> usize {
        self.all().len()
    }
    pub fn hurry(self: &Arc<Self>) -> Hurry {
        self.all().iter().for_each(|t| give_way(t, false));
        Hurry(self.clone())
    }
    pub fn end(&self) {
        let all = std::mem::take(&mut *self.all());
        all.into_iter().for_each(|t| drop(t.join()));
    }
}
impl Drop for Hurry {
    fn drop(&mut self) {
        self.0.all().iter().for_each(|t| give_way(t, true));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::gives_way;
    use std::{
        panic::{AssertUnwindSafe, catch_unwind},
        sync::mpsc::channel,
    };
    #[test]
    fn a_team_hurries_only_while_somebody_waits_for_it() {
        let team = Arc::new(Team::default());
        let (go_on, stops) = channel::<()>();
        let stops = Arc::new(Mutex::new(stops));
        for k in 0..3 {
            let stops = stops.clone();
            team.add(format!("team {k}"), move || drop(stops.lock().unwrap().recv())).unwrap();
        }
        let is = |low: bool| team.all().iter().all(|t| gives_way(t).is_none_or(|w| w == low));
        assert!(team.len() == 3 && is(true), "they begin behind the others");
        let hurry = team.hurry();
        assert!(is(false));
        drop(hurry);
        assert!(is(true));
        let fails = || -> Result<()> {
            let _hurry = team.hurry();
            assert!(is(false));
            anyhow::bail!("the card is lost")
        };
        assert!(fails().is_err() && is(true), "after an error as well");
        let crash = catch_unwind(AssertUnwindSafe(|| {
            let _hurry = team.hurry();
            panic!("on purpose")
        }));
        assert!(crash.is_err() && is(true), "and after a crash");
        drop(go_on);
        team.end();
        assert_eq!(team.len(), 0);
    }
}
