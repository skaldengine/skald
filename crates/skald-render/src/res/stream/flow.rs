//! Bestellen, abholen und wieder abgeben: was die Karte braucht, bestimmt die Reihenfolge.
use super::{CHUNK, Done, LINGER, PageJob, PartJob, SLIGHTLY, Slot, TRAYS, TURNS};
use crate::res::Resources;
use anyhow::Result;
use std::time::Duration;

impl Resources {
    pub(super) fn order(&mut self, n: u64, calm: bool) -> Result<()> {
        let s = &mut self.stream;
        if s.want.is_empty() && s.want_rays.is_empty() && s.hands.is_none() {
            return Ok(());
        }
        s.hire(&self.gpu)?;
        let h = s.hands.as_ref().unwrap();
        while s.used.front().is_some_and(|u| u.0 <= n) {
            h.give_back(s.used.pop_front().unwrap().1);
        }
        // Platz schaffen, bevor er fehlt
        let full = s.book.resident() + s.open + s.want.len().min(CHUNK) > s.book.capacity();
        if full && !s.growing && s.can_grow(&self.gpu) {
            s.growing = true;
            h.ask_chunk();
        }
        let room = TRAYS.saturating_sub(s.open);
        let mut list: Vec<(u32, f32)> = std::mem::take(&mut s.want).into_iter().collect();
        s.stats.missing = list.len();
        list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut jobs = vec![];
        if !calm {
            s.want.extend(list.iter().skip(room).copied());
        }
        for (p, _) in list.into_iter().take(room) {
            let Some(first) = s.book.owner(p) else { continue };
            let Some(model) = s.owners.get(&first).and_then(|m| self.meshes[*m as usize].model.clone()) else {
                continue;
            };
            jobs.push(PageJob { page: p, order: s.book.order(p), model, nr: p - first });
        }
        s.open += jobs.len();
        let mut parts: Vec<_> = std::mem::take(&mut s.want_rays).into_iter().collect();
        parts.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let busy = h.backlog().1;
        let parts = parts.into_iter().take(if calm { 24usize.saturating_sub(busy) } else { usize::MAX });
        let mut list = vec![];
        for ((mesh, part), _) in parts {
            let m = &mut self.meshes[mesh as usize];
            let (Some(model), Some(slot)) = (&m.model, m.rays.get_mut(part as usize)) else { continue };
            if !slot.ordered && slot.ray.is_none() {
                slot.ordered = true;
                list.push(PartJob { mesh, key: m.key, model: model.clone(), part, once: m.clear.kinds != 0 });
            }
        }
        // Teile eines Netzes hintereinander, dann baut die Karte sie gemeinsam
        list.sort_by_key(|j| j.key);
        s.open += list.len();
        h.ask(jobs, list, calm);
        Ok(())
    }

    /// Fertiges abholen. Liefert Schale und Platz der Seiten, die zu kopieren sind
    pub(super) fn take(&mut self, n: u64, most: usize, wait: Duration) -> Result<Vec<[usize; 2]>> {
        let s = &mut self.stream;
        let Some(h) = &s.hands else { return Ok(vec![]) };
        let mut wait = wait;
        let mut got = 0;
        while got < most.max(TRAYS) {
            let Ok(d) = h.rx.recv_timeout(wait) else { break };
            wait = Duration::ZERO;
            got += 1;
            match d {
                Done::Chunk(b) => {
                    s.growing = false;
                    match b {
                        Ok(b) => {
                            s.chunks.push(b);
                            s.book.grow();
                        }
                        // Mit denen, die da sind, geht es auch, nur gröber
                        Err(_) if !s.chunks.is_empty() => s.most = s.chunks.len(),
                        Err(e) => return Err(e),
                    }
                }
                Done::Field(key, b) => {
                    s.open -= 1;
                    s.sown.retain(|k| *k != key);
                    s.grown.push((key, b?));
                }
                Done::Page(p, order, tray) => {
                    s.open -= 1;
                    let tray = match tray {
                        Ok(t) => t,
                        Err(e) => {
                            // Ein zweiter Versuch ginge genauso aus. Meist wird die Datei gerade erneuert
                            log::warn!("A part of a model could not be read, it stays coarse: {e:#}");
                            s.book.lose(p, order);
                            continue;
                        }
                    };
                    if s.book.waits(p, order) { s.held.push((p, order, tray)) } else { h.give_back([tray]) }
                }
                Done::Part { mesh, key, part, once, ray } => {
                    s.open -= 1;
                    let ray = match ray {
                        Ok(r) => r,
                        Err(e) => {
                            log::warn!("Ray tracing data of a model could not be read, it stays coarse: {e:#}");
                            continue;
                        }
                    };
                    let m = &mut self.meshes[mesh as usize];
                    // Kam inzwischen Glas daran oder ging, wurde alles neu gebaut: Dann ist dieses von gestern
                    let fits = m.key == key && m.model.is_some() && once == (m.clear.kinds != 0);
                    if fits && m.rays[part as usize].ray.is_none() {
                        s.ray_bytes += ray.bytes();
                        m.rays[part as usize] = Slot { ray: Some(ray), ordered: false, used: n };
                    } else {
                        self.gpu.destroy_accel(ray.blas);
                        self.gpu.destroy_buffer(ray.data);
                    }
                }
            }
        }
        let mut copies = vec![];
        // Eine Seite kann auf eine andere aus demselben Schwung warten
        loop {
            let before = copies.len();
            for (p, order, tray) in std::mem::take(&mut s.held) {
                let ready = if s.book.waits(p, order) { s.book.ready(p) } else { None };
                match ready {
                    Some(true) if copies.len() < most => match s.book.seat(p, n) {
                        Some(slot) => copies.push([tray, slot as usize]),
                        None if s.growing => s.held.push((p, order, tray)),
                        None => {
                            s.book.cancel(p, order);
                            h.give_back([tray]);
                        }
                    },
                    Some(_) => s.held.push((p, order, tray)),
                    None => {
                        s.book.cancel(p, order);
                        h.give_back([tray]);
                    }
                }
            }
            if copies.len() == before {
                break;
            }
        }
        self.trim(n);
        Ok(copies)
    }

    /// Strahlenteile abgeben, die lange niemand brauchte, und den Speicher im Auge behalten
    fn trim(&mut self, n: u64) {
        let s = &mut self.stream;
        // Knapp ist es auch, wenn andere Programme so viel belegen, dass der Karte selbst nichts bleibt
        let packed = !self.gpu.has_room(0);
        // Ein Neuntel steht den Strahlenteilen immer zu, ein Viertel, solange sonst niemand den Platz braucht
        let ray_most = if self.gpu.has_room(s.vram / 16) { s.vram / 4 } else { s.vram / 9 };
        let heavy = s.ray_bytes > ray_most;
        let tight = heavy || packed;
        let keep = if tight { 8 } else { LINGER };
        // Reihum, nur bei Platzmangel alle: Ob ein Teil ein paar Bilder später geht, merkt niemand
        let (from, step) = if tight { (0, 1) } else { (n as usize % TURNS, TURNS) };
        s.counted.iter_mut().skip(from).step_by(step).for_each(|c| *c = 0);
        for (i, m) in self.meshes.iter_mut().enumerate().skip(from).step_by(step) {
            let parts = &mut s.counted[i % TURNS];
            for (k, r) in m.rays.iter_mut().enumerate() {
                // Von großen Netzen ist immer nur wenig da
                if r.ray.is_none() {
                    continue;
                }
                *parts += 1;
                if r.used + keep < n
                    && !m.fixed.contains(&(k as u32))
                    && let Some(r) = r.ray.take()
                {
                    s.ray_bytes -= r.bytes();
                    self.gpu.destroy_accel(r.blas);
                    self.gpu.destroy_buffer(r.data);
                }
            }
        }
        // Reicht der Platz für das Gewünschte nicht, wird alles ein wenig gröber, bis es passt
        let asked = s.stats.used + s.stats.missing;
        let short = !s.growing && !s.can_grow(&self.gpu) && asked > s.book.capacity() * 9 / 10;
        let roomy = asked < s.book.capacity() * 7 / 10;
        let light = !packed && s.ray_bytes < ray_most / 10 * 8;
        s.stats.rough = next(s.stats.rough, short, tight, roomy, light);
        s.stats.pages = s.book.resident();
        s.stats.room = s.book.capacity();
        (s.stats.ray_parts, s.stats.ray_bytes) = (s.counted.iter().sum(), s.ray_bytes);
    }
}

/// Wie grob alles im nächsten Bild ist. `short`: Den Seiten fehlt Platz, `tight`: den Strahlenteilen oder der Karte
/// selbst. Dagegen hilft gröbere Geometrie nur wenig, denn der Vorrat an Seiten gibt nichts zurück
fn next(rough: f32, short: bool, tight: bool, roomy: bool, light: bool) -> f32 {
    let k = if short || tight && rough < SLIGHTLY {
        1.02
    } else if roomy && (light || rough > SLIGHTLY * 1.02) {
        0.99
    } else {
        1.0
    };
    (rough * k).clamp(1.0, 16.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn after(from: f32, [short, tight, roomy, light]: [bool; 4]) -> f32 {
        (0..1000).fold(from, |r, _| next(r, short, tight, roomy, light))
    }
    #[test]
    fn a_full_card_does_not_break_models_up() {
        // Andere Programme belegen die Karte, die Seiten haben Platz
        let full = [false, true, true, false];
        assert!((SLIGHTLY..SLIGHTLY * 1.03).contains(&after(1.0, full)));
        assert!((SLIGHTLY..SLIGHTLY * 1.03).contains(&after(9.0, full)));
        // Nur wenn die Seiten selbst nicht reichen, wird es beliebig grob, und danach wieder fein
        assert_eq!(after(1.0, [true, false, false, true]), 16.0);
        assert_eq!(after(16.0, [false, false, true, true]), 1.0);
        assert_eq!(after(1.3, [false, false, false, true]), 1.3);
    }
}
