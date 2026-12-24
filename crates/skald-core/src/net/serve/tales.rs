//! Was sich an der Welt für immer ändert: Zerbrochenes, gefällte Pflanzen und Gegrabenes. Wer da ist, hört es gleich, wer später
//! kommt, bekommt alles auf einmal.
use super::super::{
    Net,
    letters::{Hurt, Letter, Soil},
    stage::Name,
};
use crate::world::{Broken, World};

/// So viele Pflanzen passen in eine Nachricht
const MANY: usize = 4096;

impl Net {
    pub(in crate::net) fn tell_changes(&mut self, w: &mut World) {
        self.tell_sim(w);
        self.ask_sim(w);
        w.others.tell = self.role.serve().is_some();
        let (breaks, plants) = (std::mem::take(&mut w.others.breaks), std::mem::take(&mut w.others.plants));
        let digs = std::mem::take(&mut w.others.digs);
        let Some(s) = self.role.serve() else { return };
        let late: Vec<usize> = (0..s.seats.len()).filter(|k| s.seats[*k].reads() && !s.seats[*k].told).collect();
        let lost: Vec<u32> = s.wounds.keys().filter(|id| w.get(**id).is_none()).copied().collect();
        let lost: Vec<Name> = lost.iter().filter_map(|id| s.wounds.remove(id)).collect();
        if breaks.is_empty() && plants.is_empty() && digs.is_empty() && late.is_empty() && lost.is_empty() {
            return;
        }
        let names = self.stage.names(w);
        let hurt = |id: u32, hit, late| {
            let (name, how) = (self.stage.name(&names, id)?, w.broken(id)?);
            Some(Letter::Hurt(Hurt { name, how, hit, late }))
        };
        let trees = |all: &[u64]| all.chunks(MANY).map(|c| Letter::Felled(c.to_vec())).collect::<Vec<_>>();
        let mut wounds = vec![];
        let mut news: Vec<Letter> = lost
            .into_iter()
            .map(|name| Letter::Hurt(Hurt { name, how: Broken::GONE, hit: None, late: true }))
            .collect();
        let mut note = |id: u32, l: &Letter| {
            if let Letter::Hurt(Hurt { name: name @ Name::Net(_), .. }) = l {
                wounds.push((id, *name));
            }
        };
        for (id, hit) in breaks {
            let l = hurt(id, hit, false);
            l.iter().for_each(|l| note(id, l));
            news.extend(l);
        }
        news.extend(trees(&plants));
        news.extend(digs.into_iter().map(|d| Letter::Soil(Soil::Dig(d))));
        let news: Vec<_> = news.iter().map(|l| l.write(&self.rules)).collect();
        let whole = if late.is_empty() {
            vec![]
        } else {
            let mut all: Vec<Letter> =
                w.wrecks.marked().filter_map(|id| hurt(id, None, true).inspect(|l| note(id, l))).collect();
            all.extend(w.scape.iter().flat_map(|s| trees(&s.felled.iter().copied().collect::<Vec<_>>())));
            let parts = w.dug().map_or(vec![], |d| d.pack(crate::world::PART));
            all.extend(parts.into_iter().map(|p| Letter::Soil(Soil::Part(p))));
            all.iter().map(|l| l.write(&self.rules)).collect()
        };
        let Some(s) = self.role.serve() else { return };
        s.wounds.extend(wounds);
        for k in 0..s.seats.len() {
            let list = if late.contains(&k) { &whole } else { &news };
            if s.seats[k].reads() {
                s.seats[k].told = true;
                list.iter().for_each(|b| s.write(k, b));
            }
        }
    }
}
