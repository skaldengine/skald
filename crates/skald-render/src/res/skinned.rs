//! Verformbare Figuren: Knochen und Raytracing-Netze jeder einzelnen.
use super::{Resources, face::Face};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use skald_asset::weave::Weave;
use skald_gpu::{Accel, BlasGeo, Buffer};
use std::sync::Arc;

/// Verformbare Figur. Ihre Ecken liegen jedes Bild woanders im gemeinsamen Speicher `pool`.
pub struct Skinned {
    pub mesh: u32,
    /// Raytracing-Netze: grob für die Ferne, fein erst, wenn die Figur einmal nah war
    pub far: Option<Accel>,
    pub near: Option<Accel>,
    /// Schon gebaut: grob, fein
    pub built: [bool; 2],
    pub bones: Vec<[[f32; 4]; 3]>,
    pub prev: Vec<[[f32; 4]; 3]>,
    pub fresh: bool,
    /// Erlaubter Fehler am Anfang und am Ende des laufenden Übergangs, siehe `frame/levels.rs`
    pub level: [f32; 2],
    /// Stoff, der nicht an den Knochen hängt, sondern an gerechneten Punkten
    pub cloth: Option<Drape>,
    /// Nur bei Netzen mit Formzielen oder wenn das Spiel ein Gesicht vorgibt
    pub face: Option<Face>,
}
/// Stoff einer Figur
pub struct Drape {
    weave: Arc<Weave>,
    pub threads: Buffer,
    pub count: u32,
    pub bones: Vec<[[f32; 4]; 3]>,
    pub prev: Vec<[[f32; 4]; 3]>,
    pub torn: Vec<u32>,
}
impl Drape {
    /// Fäden an den ersten `verts` Ecken, mehr zeichnet dieses Bild nicht
    pub fn threads(&self, verts: u32) -> u32 {
        self.weave.threads.partition_point(|t| t.vertex < verts) as u32
    }
}
/// Größter Platz für verformte Ecken aller Figuren eines Bildes, in Bytes: 5 Millionen Ecken
const POOL: u64 = 5_000_000 * 32;
/// Er wächst in solchen Schritten
const STEP: u64 = 4 << 20;

/// So groß wird der neue Platz, wenn `need` Bytes in einen von `have` passen sollen. `None`: Sie passen schon
fn grown(have: u64, need: u64) -> Option<u64> {
    let need = need.min(POOL);
    (need > have).then(|| (need + need / 2).next_multiple_of(STEP).min(POOL))
}

impl Resources {
    /// Verformbare Instanz eines Netzes anlegen.
    pub fn add_skinned(&mut self, mesh: u32, bones: usize) -> Result<u32> {
        ensure!(self.meshes[mesh as usize].skin != 0, "mesh '{}' has no skeleton", self.meshes[mesh as usize].name);
        let far = self.gpu.dynamic_blas(&self.skin_geo(mesh, true, 0))?;
        let m = &self.meshes[mesh as usize];
        let face = m.info.morph.as_ref().map(|_| Face::new(&self.gpu, m)).transpose()?;
        let id = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
        let new = Skinned {
            mesh,
            far: Some(far),
            near: None,
            built: [false; 2],
            bones: vec![id; bones],
            prev: vec![id; bones],
            fresh: true,
            level: [0.0; 2],
            cloth: None,
            face,
        };
        // Plätze weggeworfener Figuren wieder benutzen
        let i = self.skinned.iter().position(|s| s.far.is_none()).unwrap_or(self.skinned.len());
        self.undrape(i as u32);
        if i == self.skinned.len() {
            self.skinned.push(new);
        } else {
            self.skinned[i] = new;
        }
        Ok(i as u32)
    }
    /// Platz für die verformten Ecken dieses Bildes schaffen. Darin steht nie etwas aus dem vorigen. Rückgabe: So viele
    /// Bytes sind es, weniger als `need`, wenn der Grafikspeicher voll ist
    pub fn skin_room(&mut self, need: u64) -> u64 {
        let have = self.pool.as_ref().map_or(0, |p| p.size);
        let Some(size) = grown(have, need) else { return have };
        match self.gpu.gpu_buffer("characters", size) {
            Ok(b) => self.pool = Some(b),
            Err(e) if have == 0 => log::warn!("The characters are missing: {e:#}"),
            Err(_) => {}
        }
        self.pool.as_ref().map_or(0, |p| p.size)
    }
    /// Stoff einer Figur in diesem Bild. `torn`: ein Bit je zerrissenem Dreieck
    pub fn drape(&mut self, s: u32, w: &Arc<Weave>, bones: &[[[f32; 4]; 3]], torn: &[u32]) -> Result<()> {
        if !self.skinned[s as usize].cloth.as_ref().is_some_and(|c| Arc::ptr_eq(&c.weave, w)) {
            self.undrape(s);
            let threads = self.gpu.buffer_with("cloth", &w.threads)?;
            let (count, weave) = (w.threads.len() as u32, w.clone());
            let (bones, prev) = (bones.to_vec(), bones.to_vec());
            self.skinned[s as usize].cloth = Some(Drape { weave, threads, count, bones, prev, torn: vec![] });
        }
        let c = self.skinned[s as usize].cloth.as_mut().unwrap();
        c.bones.clear();
        c.bones.extend_from_slice(bones);
        c.torn.clear();
        c.torn.extend_from_slice(torn);
        Ok(())
    }
    pub fn undrape(&mut self, s: u32) {
        if let Some(c) = self.skinned.get_mut(s as usize).and_then(|s| s.cloth.take()) {
            self.gpu.destroy_buffer(c.threads);
        }
    }
    /// Merkposten aller Figuren nach einem nahtlosen Szenenwechsel verschieben. Ihre Raytracing-Netze liegen in der
    /// Welt und müssen neu gebaut werden.
    pub fn shift_skinned(&mut self, by: Vec3) {
        for s in &mut self.skinned {
            s.built = [false; 2];
            let cloth = s.cloth.iter_mut().flat_map(|c| &mut c.prev);
            s.prev.iter_mut().chain(cloth).for_each(|b| {
                let d = Quat::from_xyzw(by.x, by.y, by.z, 0.0) * Quat::from_array(b[0]);
                b[1].iter_mut().zip(d.to_array()).for_each(|(a, d)| *a += d * 0.5);
            });
        }
    }
    /// Figuren mit diesem Netz wegwerfen, weil es von der Karte geht. Ihre Nummern werden frei.
    pub(super) fn drop_skinned_of(&mut self, mesh: u32) {
        for s in self.skinned.iter_mut().filter(|s| s.mesh == mesh) {
            s.mesh = u32::MAX;
            s.face.take().into_iter().for_each(|mut f| f.free(&self.gpu));
            s.far.take().into_iter().chain(s.near.take()).for_each(|b| self.gpu.destroy_accel(b));
            s.cloth.take().into_iter().for_each(|c| self.gpu.destroy_buffer(c.threads));
        }
    }
    /// Raytracing-Geometrie einer Figur, deren Ecken bei `at` liegen
    pub fn skin_geo(&self, mesh: u32, far: bool, at: u64) -> BlasGeo {
        let m = &self.meshes[mesh as usize];
        let first = m.info.rt_far;
        let (skip, tris) = if far { (first, m.rt_all - first) } else { (0, first) };
        BlasGeo {
            vertices: at + self.pool.as_ref().map_or(0, |p| p.addr),
            stride: 32,
            vertex_count: m.vertex_count,
            indices: m.gpu.rt_idx + skip as u64 * 12,
            tris,
            opaque: !m.cut,
            once: m.clear.kinds != 0,
        }
    }

    /// Alle verformbaren Instanzen wegwerfen, z. B. weil ihr Netz ausgetauscht wurde.
    pub fn drop_skinned(&mut self) {
        for mut s in self.skinned.drain(..) {
            s.face.take().into_iter().for_each(|mut f| f.free(&self.gpu));
            s.far.into_iter().chain(s.near).for_each(|b| self.gpu.destroy_accel(b));
            s.cloth.into_iter().for_each(|c| self.gpu.destroy_buffer(c.threads));
        }
        self.pool = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_for_characters_grows_with_them() {
        assert_eq!(grown(0, 0), None);
        assert_eq!(grown(0, 100_000 * 32), Some(8 << 20));
        assert_eq!(grown(8 << 20, 8 << 20), None);
        assert_eq!(grown(8 << 20, (8 << 20) + 256), Some(16 << 20));
        assert_eq!((grown(0, POOL * 3), grown(POOL, POOL * 3)), (Some(POOL), None));
    }
}
