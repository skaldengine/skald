//! Felder auf der Karte und was die Shader über sie wissen müssen.
use super::{
    BLOCK,
    crowd::Herd,
    kinds::{has_own, kind, snow, widest},
    laid::{GONE, Laid},
};
use crate::{
    View,
    frame::{Mirror, Rays},
    gpu_types::InstanceGpu,
    res::Resources,
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Buffer, Cmd, Gpu};
use std::collections::HashMap;

/// Gegenstück: `Kind` in shaders/fields.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct KindGpu {
    pub mesh: u32,
    pub flags: u32,
    pub lod_bias: f32,
    /// Eigene Sichtweite, 0 = die des Felds, und bis zu welchem Teil davon in diesem Bild etwas steht
    pub far: f32,
    pub limit: f32,
    /// Ab 0: Steht nach außen hin dünner, und nur dieser Anteil. Darunter: nicht
    pub amount: f32,
    /// So weit verschiebt ein Shader des Spiels die Ecken
    pub reach: f32,
    /// Eigene Materialien: Stelle in `FieldGpu::paints`, um 1 höher. 0 = die des Netzes
    pub paint: u32,
    /// Bogen mit seinen Bildern, `u32::MAX` = keiner. Siehe `frame/portraits`
    pub sheet: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FieldGpu {
    pub seeds: u64,
    pub blocks: u64,
    pub kinds: u64,
    pub count: u32,
    pub block_count: u32,
    pub snow: f32,
    pub far: f32,
    pub rt: u32,
    /// Echter Schnee liegt mindestens so hoch
    pub least: f32,
    /// Dieser Anteil fehlt auf schwachen Karten, nah bleibt alles stehen
    pub fewer: f32,
    /// So weit verschiebt ein Shader des Spiels die Ecken höchstens, bei allen Modellen
    pub reach: f32,
    /// Gehende statt fester Kopien, 0 = keine. Siehe `crowd.rs`
    pub walkers: u64,
    pub gaits: u64,
    pub part: f32,
    pub was: f32,
    pub time: f32,
    pub pad_w: u32,
    /// Nummern von Materialien, siehe `KindGpu::paint`
    pub paints: u64,
    /// Je Block eigene Sichtweite, bei Gras negativ, und seit wann er wächst. 0 = es gilt nur `far`. Dazu die Grenze
    /// dieses Bildes: für Gras und für alles andere
    pub marks: u64,
    pub limit: [f32; 2],
}
/// Platz für sichtbare Kopien: am Anfang und höchstens
const ROWS: u32 = 1 << 16;
const MOST_ROWS: u32 = 1 << 20;
/// Der Platz für die Dinge wächst in solchen Schritten, damit die nahen Kopien dahinter liegen bleiben können
const THINGS: u32 = 2048;
/// Der ganze Platz vor den sichtbaren Kopien wächst in solchen
const FRONT: u32 = 1 << 15;

/// So viele Zeilen braucht es, wenn ein Bild `seen` Kopien zeigen will. Jede kostet 240 Bytes: lieber einmal öfter
/// wachsen als gleich doppelt so viele
fn enough(rows: u32, seen: u32) -> u32 {
    let mut rows = rows.max(ROWS);
    while seen > rows / 4 * 3 && rows < MOST_ROWS {
        rows = (rows + (rows / 4).next_multiple_of(ROWS)).min(MOST_ROWS);
    }
    rows
}

struct Bed {
    buf: Buffer,
    /// Beginn der Blöcke
    blocks: u64,
    used: u64,
    /// Fassung des Felds, die auf der Karte liegt
    version: u64,
}
#[derive(Default)]
pub struct Fields {
    beds: HashMap<u64, Bed>,
    /// Bestellte Felder mit der Fassung, die unterwegs ist
    sown: HashMap<u64, u64>,
    /// Zeilen der Instanztabelle: vorn die Dinge, bei Feldern dann die nahen Kopien, dahinter schreibt die Karte
    table: Option<Buffer>,
    /// Was von den Dingen schon darin steht
    card: Mirror<InstanceGpu>,
    rows: u32,
    herd: Option<Herd>,
    /// Hier beginnen die nahen Kopien, und wann der Platz davor zuletzt gebraucht wurde
    first: u32,
    tight: u64,
    laid: Laid,
    pub near: super::near::Near,
}
/// Die Felder eines Bildes
#[derive(Default)]
pub struct FieldSet {
    pub at: u64,
    /// Blöcke jedes Felds
    pub blocks: Vec<u32>,
    /// Eine der Kopien hat ein Material mit einem Shader des Spiels
    pub own: bool,
}

impl Fields {
    /// Fehlende anlegen. `wait`: jetzt gleich, sonst eins je Bild
    pub fn prepare(&mut self, res: &mut Resources, v: &View, n: u64, wait: bool) -> Result<()> {
        for f in &v.fields {
            if let Some(b) = self.beds.get_mut(&f.key) {
                b.used = n;
            } else if wait || !res.stream.sowing() {
                res.sow(f, !wait)?;
                self.sown.entry(f.key).or_insert(f.version);
            }
        }
        for (key, buf) in res.grown(n, wait)? {
            let version = self.sown.remove(&key).unwrap_or(0);
            if let Some(f) = v.fields.iter().find(|f| f.key == key) {
                self.beds.insert(key, Bed { buf, blocks: size_of_val(&f.seeds[..]) as u64, used: n, version });
            } else {
                res.gpu.destroy_buffer(buf);
            }
        }
        let old: Vec<u64> = self.beds.iter().filter(|b| b.1.used + 120 < n).map(|b| *b.0).collect();
        for k in old {
            res.gpu.destroy_buffer(self.beds.remove(&k).unwrap().buf);
        }
        Ok(())
    }
    /// Alles in eine Tabelle: die Dinge, die nahen Kopien samt ihren Einträgen für die Strahlen und Platz für die sichtbaren,
    /// von denen zuletzt `seen` im Bild waren. Ohne Felder (`None`) stehen dort nur die Dinge. Von allem reist nur, was
    /// sich geändert hat. `now`: Nummer des Bildes. Rückgabe: Adresse, erste freie Zeile und wie viele
    pub fn lay(
        &mut self,
        gpu: &Gpu,
        cmd: &Cmd,
        things: &[InstanceGpu],
        rays: &mut Rays,
        seen: Option<u32>,
        now: u64,
    ) -> Result<(u64, [u32; 2])> {
        let n = things.len() as u32;
        let Some(seen) = seen else { return self.lay_things(gpu, cmd, things) };
        self.rows = enough(self.rows, seen);
        if n + 2 * THINGS >= self.first {
            self.tight = now;
        }
        // Kürzer wird er erst nach einer Weile: Jede Kamera hat etwas andere Zeilen
        if n > self.first || now > self.tight + GONE {
            self.first = (n + THINGS / 2).next_multiple_of(THINGS);
            self.tight = now;
        }
        let who = self.near.id();
        let at = self.laid.take(self.first, who, self.near.end(), now);
        let free = self.laid.end();
        let (table, card) = self.room(gpu, free.next_multiple_of(FRONT) + self.rows)?;
        let (addr, parts) = (table.addr, card.news(things));
        cmd.barrier();
        card.send(cmd, table, things, &parts);
        let all = self.laid.fill(who);
        self.near.upload(cmd, self.table.as_ref().unwrap(), at, all);
        cmd.barrier();
        self.near.rays(at, rays);
        Ok((addr, [free, self.rows]))
    }
    /// So viele Kopien wollte ein Bild zeigen. Fehlten welche, weil die Tabelle zu kurz war? Das nächste hat Platz dafür
    pub fn cramped(&mut self, seen: u32) -> bool {
        let old = self.rows.max(ROWS);
        self.rows = enough(old, seen);
        seen > old && self.rows > old
    }
    fn lay_things(&mut self, gpu: &Gpu, cmd: &Cmd, things: &[InstanceGpu]) -> Result<(u64, [u32; 2])> {
        let n = things.len() as u32;
        // Dort lagen vielleicht nahe Kopien
        if n > self.first {
            self.laid.forget();
        }
        let (table, card) = self.room(gpu, n.next_multiple_of(THINGS).max(THINGS))?;
        let parts = card.news(things);
        if !parts.is_empty() {
            cmd.barrier();
            card.send(cmd, table, things, &parts);
            cmd.barrier();
        }
        Ok((table.addr, [n, 0]))
    }
    /// Die Tabelle mit Platz für so viele Zeilen
    fn room(&mut self, gpu: &Gpu, rows: u32) -> Result<(&Buffer, &mut Mirror<InstanceGpu>)> {
        let need = rows as u64 * size_of::<InstanceGpu>() as u64;
        if self.table.as_ref().is_none_or(|b| b.size < need) {
            self.table = Some(gpu.gpu_buffer("instances", need)?);
            self.card.forget();
        }
        // Neu, oder das letzte Bild ging nie ab: Auch die nahen Kopien sind dann nicht da
        if !self.card.is_there() {
            self.laid.forget();
        }
        Ok((self.table.as_ref().unwrap(), &mut self.card))
    }
    /// Beim nächsten Mal reist alles noch einmal
    pub fn forget(&mut self) {
        self.card.forget();
    }
    /// Verborgene und wiedergekehrte Kopien nachtragen, blockweise
    fn update(&mut self, cmd: &Cmd, v: &View) {
        let old: Vec<_> =
            v.fields.iter().filter(|f| self.beds.get(&f.key).is_some_and(|b| b.version != f.version)).collect();
        if old.is_empty() {
            return;
        }
        cmd.barrier();
        for f in old {
            let Some(b) = self.beds.get_mut(&f.key) else { continue };
            for k in f.since(b.version).unwrap_or_else(|| (0..f.blocks.len() as u32).collect()) {
                let from = k as usize * BLOCK;
                let some = &f.seeds[from..f.seeds.len().min(from + BLOCK)];
                cmd.upload(&b.buf, (from * size_of::<super::Seed>()) as u64, some);
            }
            b.version = f.version;
        }
        cmd.barrier();
    }
    /// `sheet`: Bogen mit den Bildern eines Netzes
    pub fn list(&mut self, cmd: &Cmd, res: &Resources, v: &View, sheet: &dyn Fn(u32) -> u32) -> Result<FieldSet> {
        self.update(cmd, v);
        let (mut all, mut blocks) = (vec![], vec![]);
        for f in &v.fields {
            let Some(b) = self.beds.get(&f.key) else { continue };
            let kinds: Vec<KindGpu> = f.looks.models.iter().map(|m| kind(res, m, f, sheet)).collect();
            all.push(FieldGpu {
                seeds: b.buf.addr,
                blocks: b.buf.addr + b.blocks,
                kinds: cmd.data(&kinds),
                count: f.seeds.len() as u32,
                block_count: f.blocks.len() as u32,
                snow: snow(f, v),
                far: f.looks.far,
                rt: f.looks.rt as u32,
                least: v.snow_least,
                fewer: if f.looks.rt || f.looks.far <= 0.0 { 0.0 } else { v.fewer },
                reach: widest(&kinds),
                ..Zeroable::zeroed()
            });
            blocks.push(f.blocks.len() as u32);
        }
        if let Some(f) = v.growth.as_ref().map(|g| g.field(cmd, res, v, sheet)).transpose()?.flatten() {
            all.push(f);
            blocks.push(f.block_count);
        }
        if let Some(f) = Herd::follow(&mut self.herd, cmd, res, v.crowd.as_ref())? {
            all.push(f);
            blocks.push(f.block_count);
        }
        let own = res.own.any() && has_own(res, v);
        Ok(FieldSet { at: if all.is_empty() { 0 } else { cmd.data(&all) }, blocks, own })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_picture_that_lacks_copies_is_drawn_again() {
        let mut f = Fields::default();
        assert!(!f.cramped(0) && !f.cramped(ROWS));
        // Der erste Blick in einen dichten Wald: Danach reicht der Platz, und noch einmal wächst er nicht
        assert!(f.cramped(180_000) && !f.cramped(180_000) && f.rows > 180_000);
        // Mehr als alles geht nicht, dann wäre auch jedes weitere Bild umsonst
        assert!(f.cramped(MOST_ROWS * 2) && !f.cramped(MOST_ROWS * 2));
    }
}
