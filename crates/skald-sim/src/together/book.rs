//! Beim Server: wer welche Befehle schon kennt. Wer neu ist, bekommt einen Spielstand und danach alles, was seitdem
//! befohlen wurde.
use super::{Head, MAGIC, Past, Start, files, past::weight};
use crate::{
    Sim,
    deed::Deed,
    save::pack::{Raw, pack},
    share::Viewer,
};
use anyhow::{Context, Result};
use std::{collections::BTreeMap, sync::Arc};

/// Einen so alten Spielstand bekommt noch, wer neu dazukommt: Kommen viele zugleich, wird nur einer geschrieben
const RECENT: u32 = 400;
/// So viele Bytes Befehle gehen in ein Paket
const LOAD: usize = 1 << 20;
/// So viel mehr als sonst darf es sein, solange ein Spielstand unterwegs ist
const LEVEL: usize = 4;
/// Und so groß ist ein Stück davon höchstens
const PIECE: usize = 1 << 20;

struct Kept {
    bytes: Arc<Vec<u8>>,
    tick: u32,
    /// Ab hier fehlen dem Spielstand Befehle und Prüfsummen
    deed: u64,
    sum: u64,
}
struct Reader {
    /// Was als Nächstes kommt
    deed: u64,
    sum: u64,
    /// Der Spielstand und wie viel davon schon weg ist
    save: Option<(Arc<Vec<u8>>, usize)>,
    refused: Vec<(String, String)>,
}
#[derive(Default)]
pub struct Book {
    readers: BTreeMap<usize, Reader>,
    kept: Option<Kept>,
}
impl Book {
    /// Einmal vor den Paketen dieser Runde: vergessen, was jeder weiß
    pub fn look(&mut self, s: &mut Sim) {
        self.kept = self.kept.take().filter(|k| s.clock.tick.saturating_sub(k.tick) < RECENT);
        let Some(p) = &mut s.past else { return };
        let all = self.readers.values().map(|r| (r.deed, r.sum)).chain(self.kept.iter().map(|k| (k.deed, k.sum)));
        match all.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1))) {
            Some((deed, sum)) => p.forget(deed, sum),
            // Niemand rechnet mehr mit
            None => s.past = None,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.readers.is_empty()
    }
    /// Er ist weg oder fängt von vorn an
    pub fn forget(&mut self, seat: usize) {
        self.readers.remove(&seat);
    }
    /// Eine Bitte dieses Gastes ging nicht
    pub fn refuse(&mut self, seat: usize, what: &str, why: String) {
        if let Some(r) = self.readers.get_mut(&seat).filter(|r| r.refused.len() < 32) {
            r.refused.push((what.into(), why));
        }
    }
    /// Jemand Neues. Der Spielstand entsteht im selben Bild, bei einer großen Stadt dauert das einige Millisekunden
    fn welcome(&mut self, s: &mut Sim) -> Result<Reader> {
        let there = |k: &Kept, p: &Past| p.deeds.since(k.deed).is_some() && p.sums.since(k.sum).is_some();
        if !self.kept.as_ref().zip(s.past.as_ref()).is_some_and(|(k, p)| there(k, p)) {
            s.past.get_or_insert_default();
            s.obey(Deed::Level)?;
            let bytes = Arc::new(s.save_whole()?);
            let p = s.past.get_or_insert_default();
            self.kept = Some(Kept { bytes, tick: s.clock.tick, deed: p.deeds.end(), sum: p.sums.end() });
        }
        let k = self.kept.as_ref().context("there is no saved simulation to send")?;
        Ok(Reader { deed: k.deed, sum: k.sum, save: Some((k.bytes.clone(), 0)), refused: vec![] })
    }
    /// Alles, was dieser jetzt erfahren soll. Wer zu weit zurückliegt, fängt von vorn an
    pub fn pack(&mut self, s: &mut Sim, to: Viewer) -> Result<Vec<u8>> {
        let old = self.readers.remove(&to.seat);
        let knows = |r: &Reader| {
            let p = s.past.as_ref();
            p.is_some_and(|p| p.deeds.since(r.deed).is_some() && p.sums.since(r.sum).is_some())
        };
        let mut r = match old {
            Some(r) if knows(&r) => r,
            _ => self.welcome(s)?,
        };
        let mut head = Head {
            tick: s.clock.tick,
            until: s.clock.tick,
            speed: s.clock.speed,
            paused: s.clock.paused,
            start: None,
            deeds: vec![],
            sums: vec![],
            refused: std::mem::take(&mut r.refused),
        };
        let mut piece = vec![];
        if let Some((save, at)) = &mut r.save {
            if *at == 0 {
                head.start = Some(Start { size: save.len() as u32, files: files(s) });
            }
            let end = save.len().min(*at + (to.bytes * LEVEL).clamp(1024, PIECE));
            piece.extend_from_slice(&save[*at..end]);
            *at = end;
        }
        r.save = r.save.filter(|(b, at)| *at < b.len());
        let p = s.past.as_ref().context("nobody wrote down what happened")?;
        let mut heavy = 0;
        for (tick, d) in p.deeds.since(r.deed).into_iter().flatten() {
            if heavy > LOAD {
                // Der Rest kommt mit dem nächsten. Bis zu diesem Schritt fehlt nichts
                head.until = *tick;
                break;
            }
            heavy += weight(d);
            head.deeds.push((*tick, d.clone()));
        }
        r.deed += head.deeds.len() as u64;
        let sums = p.sums.since(r.sum).into_iter().flatten().take_while(|c| c.0 <= head.until);
        head.sums = sums.cloned().collect();
        r.sum += head.sums.len() as u64;
        self.readers.insert(to.seat, r);
        write(&head, &piece)
    }
}
fn write(head: &Head, piece: &[u8]) -> Result<Vec<u8>> {
    let text = serde_json::to_vec(head)?;
    let size = (text.len() as u32).to_le_bytes();
    let mut all = vec![Raw::Text(&size), Raw::Text(&text)];
    all.extend(head.deeds.iter().filter_map(|(_, d)| match d {
        Deed::Write { vals, .. } => Some(Raw::Word(vals)),
        _ => None,
    }));
    let mut out = MAGIC.to_vec();
    out.extend((piece.len() as u32).to_le_bytes());
    out.extend_from_slice(piece);
    out.extend(pack(&all)?);
    Ok(out)
}
