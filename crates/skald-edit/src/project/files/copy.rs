use super::{
    super::{Named, Project, named::replaced},
    Plan, last,
    turn::{Shift, copy, stamp},
};
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeMap, fs, path::Path};

impl Project {
    pub fn plan_copy(&self, from: &str, to: &str) -> Plan {
        let label = format!("Copy {} to {}", last(from), last(to));
        let mut plan = Plan { label, copy: true, ..Plan::default() };
        if let Err(e) = self.may_copy(from, to) {
            plan.refusals.push(format!("{e:#}"));
            return plan;
        }
        let moves = self.along(from, Some(to));
        for (from, to) in moves.iter().filter_map(|(from, to)| Some((from, to.as_ref()?))) {
            if let Err(e) = self.has_room(from, to) {
                plan.refusals.push(format!("{e:#}"));
            }
        }
        plan.moves = moves;
        if !plan.refusals.is_empty() {
            return plan;
        }
        self.look(&mut plan, None);
        plan.refusals.clear();
        plan.notes.clear();
        let inside = |file: &str| matches!(plan.goes(file), Some(Some(_)));
        let places = plan.places.iter().filter(|p| inside(&p.found.file)).cloned().collect();
        let guesses = plan.guesses.iter().filter(|g| inside(&g.file)).cloned().collect();
        let unread = plan.unread.iter().filter(|f| inside(f)).cloned().collect();
        (plan.places, plan.guesses, plan.unread) = (places, guesses, unread);
        plan
    }
    fn may_copy(&self, from: &str, to: &str) -> Result<()> {
        ensure!(!from.eq_ignore_ascii_case(to), "The copy needs another name");
        if !matches!(Named::of_file(from), Some((Named::Script, _))) {
            self.may_leave(from)?;
        }
        ensure!(self.is_there(from), "There is no {from} in this game");
        self.may_fit(from, to)
    }
    pub(super) fn copy_out(&mut self, plan: &Plan) -> Result<()> {
        let stage = self.trash.join(stamp());
        let done = self.fill_stage(plan, &stage).and_then(|_| {
            let all = plan.moves.iter().filter_map(|m| m.1.as_ref());
            let shift =
                |to: &String| Shift::Carry { from: stage.join(to), to: self.game.join(to), made: vec![], kept: vec![] };
            let shifts = all.map(shift).collect();
            let mut step = self.step_of(&plan.label, shifts);
            self.turn(&mut step, true)?;
            self.keep(step);
            Ok(())
        });
        if done.is_err() {
            fs::remove_dir_all(&stage).ok();
        }
        done
    }
    fn fill_stage(&self, plan: &Plan, stage: &Path) -> Result<()> {
        for (from, to) in &plan.moves {
            let Some(to) = to else { continue };
            let new = stage.join(to);
            let what = || format!("{from} cannot be copied");
            fs::create_dir_all(new.parent().unwrap_or(stage)).with_context(what)?;
            copy(&self.game.join(from), &new).with_context(what)?;
        }
        let mut files: BTreeMap<&str, Vec<_>> = BTreeMap::new();
        for p in plan.places.iter().filter(|p| p.on) {
            files.entry(&p.found.file).or_default().push((&p.found, p.new.clone()));
        }
        for (file, places) in files {
            let Some(Some(to)) = plan.goes(file) else { continue };
            let (path, text) = (stage.join(to), self.now(file).with_context(|| format!("{file} is missing"))?);
            let old = fs::read_to_string(&path).with_context(|| format!("{file} cannot be read"))?;
            let new = replaced(file, text, places)?;
            let new = if old.contains("\r\n") { new.replace('\n', "\r\n") } else { new };
            let marked = |t: &str| t.starts_with('\u{feff}');
            let mark = if marked(&old) && !marked(&new) { "\u{feff}" } else { "" };
            fs::write(&path, format!("{mark}{new}")).with_context(|| format!("{file} cannot be copied"))?;
        }
        Ok(())
    }
}
