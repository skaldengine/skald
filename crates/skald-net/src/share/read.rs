//! Ein Paket des Servers in den Spiegel übernehmen.
use super::{Birth, Copy, Mirror, shelf::texts_in};
use crate::bits::{Bad, Got, Reader};
use std::collections::VecDeque;

/// Weiter zählt kein Server: Bei 240 Schritten je Sekunde sind das über 200 Tage in derselben Szene
const LAST: u32 = u32::MAX - (1 << 20);

impl Mirror {
    /// Gibt den Schritt des Pakets zurück und den Teil, der nur diesem Mitspieler gilt. Nach einem Fehler passt der
    /// Spiegel nicht mehr zum Regal, dann hilft nur [`Mirror::reset`] und eine Bitte an den Server
    pub fn read(&mut self, data: &[u8]) -> Got<(u32, Option<Vec<u8>>)> {
        let mut r = Reader::new(data);
        let tick = r.get(32)?;
        let mine = if r.bit()? { Some(r.blob(1 << 16)?) } else { None };
        if tick == 0 || tick > LAST {
            return Err(Bad("time"));
        }
        while r.bit()? {
            self.thing(&mut r, tick)?;
        }
        if tick > self.newest {
            self.newest = tick;
            // Grabsteine und Vergangenheit, die niemand mehr braucht
            self.things.retain(|_, c| c.gone.is_none_or(|g| g + 600 > tick));
            while self.before.front().is_some_and(|b| b.0 + 600 < tick) {
                self.before.pop_front();
            }
        }
        // Auch wenn die Zeit stehen bleibt, sammelt sich nichts an
        self.before.drain(..self.before.len().saturating_sub(4096));
        if self.texts.is_crowded() {
            let old = self.before.iter().map(|b| (b.2.plan, &b.2.past));
            let used = texts_in(&self.plans, self.things.values().map(|c| (c.plan, &c.past)).chain(old));
            self.texts.retain(&used);
        }
        Ok((tick, mine))
    }
    fn thing(&mut self, r: &mut Reader, tick: u32) -> Got<()> {
        let id = r.get(16)? as u16;
        let op = r.get(2)?;
        match op {
            0 => self.update(r, tick, id),
            1 => self.full(r, tick, id, false),
            3 => self.full(r, tick, id, true),
            2 => {
                if let Some(c) = self.things.get_mut(&id).filter(|c| c.gone.is_none() && c.born <= tick) {
                    c.gone = Some(tick);
                    self.went.push((id, c.birth));
                    self.came.retain(|i| *i != id);
                }
                Ok(())
            }
            _ => Err(Bad("kind of update")),
        }
    }
    fn update(&mut self, r: &mut Reader, tick: u32, id: u16) -> Got<()> {
        let c = self.things.get_mut(&id).ok_or(Bad("an unknown entity"))?;
        // Ein verspätetes Paket meint vielleicht das vorige Leben dieser Nummer. Zu lesen ist es trotzdem
        let old = self.before.iter_mut().rev().find(|b| b.1 == id && b.2.born <= tick).filter(|_| tick < c.born);
        let c = old.map_or(c, |b| &mut b.2);
        let plan = &self.plans[c.plan];
        let ago = r.small()?;
        let base = tick.checked_sub(ago).filter(|b| *b < tick).ok_or(Bad("time"))?;
        let k = c.past.iter().rposition(|p| p.0 <= base).ok_or(Bad("a state that is not here"))?;
        let old = c.past[k].1.clone();
        let rest = if r.bit()? { Some(tick.checked_sub(r.small()?).ok_or(Bad("time"))?) } else { None };
        let from = if rest.is_some() { old.clone() } else { plan.guess(&old, ago as f64 / self.rate) };
        let new = cells(r, plan, &from, &mut self.texts)?;
        if c.gone.is_some_and(|g| g >= tick) {
            return Ok(());
        }
        // Älteres als die Grundlage benutzt der Server nie wieder. Etwas davon braucht noch das Bild
        let old_enough = base.saturating_sub((self.rate * 0.5) as u32);
        while c.past.len() > 2 && c.past[1].0 < old_enough {
            c.past.pop_front();
        }
        // Bis dahin stand es still: Die Bewegung beginnt erst einen Schritt vor der Änderung
        if let Some(t) = rest.map(|t| t.saturating_sub(2)).filter(|t| *t > c.newest()) {
            c.keep(t, old);
        }
        c.keep(tick, new);
        Ok(())
    }
    /// `veiled`: Es ist verborgen, hier steht nur, was trotzdem jeder erfährt
    fn full(&mut self, r: &mut Reader, tick: u32, id: u16, veiled: bool) -> Got<()> {
        let p = r.get(9)? as usize;
        let plan = self.plans.get(p).ok_or(Bad("kind of entity"))?;
        let kind = r.get(2)?;
        let n = r.small()?;
        let birth = match kind {
            0 => Birth::Scene(n),
            1 => Birth::Made(n),
            2 => Birth::State,
            _ => return Err(Bad("origin of an entity")),
        };
        let mut new = cells(r, plan, &plan.blank(), &mut self.texts)?;
        if veiled {
            new[plan.veil.ok_or(Bad("kind of entity"))?] = 1;
        }
        let old = self.things.get_mut(&id);
        if let Some(c) = old {
            // Die Sorte zählt mit: Zu einem anderen Plan passen die Zellen nicht
            let same = (c.plan, c.birth) == (p, birth);
            if c.gone.is_some_and(|g| g > tick) || (!same && c.newest() > tick) {
                return Ok(());
            }
            if c.gone.is_none() && same {
                // Ein Verschwinden von davor kommt vielleicht noch, es gilt nicht mehr
                c.born = c.born.max(tick);
                if let Some(old) = c.past.iter().rev().find(|p| p.0 <= tick).filter(|_| veiled && c.plan == p) {
                    plan.keep(&mut new, &old.1);
                }
                c.keep(tick, new);
                return Ok(());
            }
            if c.gone.is_none() {
                self.went.push((id, c.birth));
            }
        }
        let past = VecDeque::from([(tick, new)]);
        let old = self.things.insert(id, Copy { plan: p, birth, born: tick, past, gone: None });
        self.before.extend(old.map(|c| (tick, id, c)));
        self.came.push(id);
        Ok(())
    }
}
fn cells(r: &mut Reader, plan: &super::Plan, old: &[i32], texts: &mut super::Texts) -> Got<Box<[i32]>> {
    let mut new: Box<[i32]> = old.into();
    let mask = plan.fields.iter().map(|_| r.bit()).collect::<Got<Vec<_>>>()?;
    for f in plan.fields.iter().zip(mask).filter(|m| m.1).map(|m| m.0) {
        f.kind.read(r, &old[f.span()], &mut new[f.span()], texts)?;
    }
    Ok(new)
}

#[cfg(test)]
mod tests {
    use super::super::*;
    /// Ein Server, der sich über die Sorte eines Dings widerspricht, bringt niemanden zum Absturz
    #[test]
    fn a_thing_may_come_back_as_another_kind() {
        let (mut a, mut b) = (Plan::new("a"), Plan::new("b"));
        a.add("x", Kind::Number);
        for name in ["x", "y", "z"] {
            b.add(name, Kind::Number);
        }
        let plans = vec![a, b];
        let mut m = Mirror::new(plans.clone(), 60.0);
        for (k, plan) in [0, 1, 0].into_iter().enumerate() {
            let mut s = Shelf::new(plans.clone(), 60.0);
            s.now = 100 * (k as u32 + 1);
            let id = s.add(plan, Birth::Scene(1)).unwrap();
            let mut v = View::new(0);
            for step in 1..4 {
                s.now += 2;
                let (f, mut c) = (plans[plan].fields.last().unwrap(), plans[plan].blank());
                f.kind.pack(&Value::Number(step as f64), &mut s.texts, &mut c[f.span()]).unwrap();
                s.put(id, &c);
                for (tag, data) in v.pack(&s, glam::Vec3::ZERO, b"", 4000) {
                    m.read(&data).unwrap();
                    v.fate(tag, true);
                }
            }
            let c = m.get(id).unwrap();
            assert_eq!((c.plan, m.value(c, plans[plan].fields.len() - 1)), (plan, Value::Number(3.0)));
        }
    }
}
