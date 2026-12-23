//! Ein Block Cluster, so wie die Karte ihn liest: erst die Cluster, dann ihre Ecken, dann ihre Dreiecke. Alle Verweise
//! zählen ab dem Beginn des Blocks, er darf also überall liegen. In der Datei steht er verdichtet.
use super::quant::Corner;
use anyhow::{Context, Result, ensure};
use bytemuck::{Pod, Zeroable};

/// Cluster, wie er auf der Karte liegt. Gegenstück: `Cluster` in shaders/common.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct PageCluster {
    pub sphere: [f32; 4],
    /// Hülle der Gruppe, aus der er vereinfacht wurde
    pub lod_sphere: [f32; 4],
    /// Bereich der UV: Anfang und Schrittweite
    pub uv: [f32; 4],
    pub cone: [i8; 4],
    /// Beginn der Ecken und der Dreiecke, in 4 Bytes ab dem Anfang des Blocks. Figuren: Platz in ihren Listen
    pub vert_off: u32,
    pub tri_off: u32,
    /// Bits 0–7 Ecken, 8–15 Dreiecke, 16–31 Material
    pub counts: u32,
    pub lod_error: f32,
    pub parent_error: f32,
    /// Seite mit der feineren Fassung, [`FINEST`] oder [`HERE`]
    pub child: u32,
    /// Halme und Blätter wachsen stufenlos auf die gröbere Stufe zu: ein Bit je Halm, der dabei verschwindet, dazu
    /// [`GROW_BLADES`] oder [`GROW_CARDS`]. Der Nachbar eines Halms (Nummer ^ 1) ist der andere des Paars. 0 = kein Halm
    pub grow: u32,
}
/// Gehört zu Halmen und Blättern, wechselt die Stufe aber auf einmal
pub const GROW_NOT: u32 = 1 << 29;
/// Jeder Halm ist ein Dreieck, seine drei Ecken stehen hintereinander: zwei an der Wurzel, die Spitze
pub const GROW_BLADES: u32 = 1 << 30;
/// Jedes Blatt ist ein Viereck, seine vier Ecken stehen hintereinander
pub const GROW_CARDS: u32 = 1 << 31;
/// Es gibt nichts Feineres
pub const FINEST: u32 = u32::MAX;
/// Die feinere Fassung liegt immer auf der Karte
pub const HERE: u32 = u32::MAX - 1;

impl PageCluster {
    pub fn verts(&self) -> usize {
        (self.counts & 0xff) as usize
    }
    pub fn tris(&self) -> usize {
        (self.counts >> 8 & 0xff) as usize
    }
}

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Blob {
    pub clusters: Vec<PageCluster>,
    pub corners: Vec<Corner>,
    pub tris: Vec<[u8; 3]>,
}
/// Bytes eines Clusters auf der Karte
pub fn cluster_size(verts: usize, tris: usize) -> usize {
    size_of::<PageCluster>() + verts * size_of::<Corner>() + (tris * 3).next_multiple_of(4)
}

/// Ecke in der Datei: jede Achse für sich, das packt sich besser
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct Wide {
    pos: [u32; 3],
    frame: u32,
    uv: [u16; 2],
    color: [u8; 4],
}
const HEAD: usize = 20;

impl Blob {
    /// Bytes auf der Karte
    pub fn size(&self) -> usize {
        self.clusters.iter().map(|c| cluster_size(c.verts(), c.tris())).sum()
    }
    /// Verweise eintragen, danach stimmt der Block überall
    pub fn link(&mut self) {
        let mut at = self.clusters.len() * size_of::<PageCluster>() / 4;
        for c in &mut self.clusters {
            c.vert_off = at as u32;
            at += c.verts() * size_of::<Corner>() / 4;
        }
        for c in &mut self.clusters {
            c.tri_off = at as u32;
            at += (c.tris() * 3).div_ceil(4);
        }
    }
    /// Für die Karte
    pub fn write(&self, out: &mut [u8]) {
        let c: &[u8] = bytemuck::cast_slice(&self.clusters);
        let v: &[u8] = bytemuck::cast_slice(&self.corners);
        out[..c.len()].copy_from_slice(c);
        out[c.len()..c.len() + v.len()].copy_from_slice(v);
        let mut from = 0;
        for c in &self.clusters {
            let t: &[u8] = bytemuck::cast_slice(&self.tris[from..from + c.tris()]);
            out[c.tri_off as usize * 4..][..t.len()].copy_from_slice(t);
            from += c.tris();
        }
    }
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = vec![0; self.size()];
        self.write(&mut out);
        out
    }

    /// Für die Datei
    pub fn encode(&self) -> Result<Vec<u8>> {
        let wide: Vec<Wide> = self
            .corners
            .iter()
            .map(|c| {
                let [x, y, z] = c.cell();
                Wide { pos: [x | c.pos[1] & 1 << 31, y, z], frame: c.frame, uv: c.uv, color: c.color }
            })
            .collect();
        let (c, v) = (meshopt::encode_vertex_buffer(&self.clusters)?, meshopt::encode_vertex_buffer(&wide)?);
        let mut out = vec![];
        for n in [self.clusters.len(), self.corners.len(), self.tris.len(), c.len(), v.len()] {
            out.extend((n as u32).to_le_bytes());
        }
        out.extend(c);
        out.extend(v);
        // Jede Zahl als Abstand zur vorigen: Nachbarn haben nahe Nummern
        let mut last = 0u8;
        for t in self.tris.as_flattened() {
            out.push(t.wrapping_sub(last));
            last = *t;
        }
        Ok(zstd::bulk::compress(&out, 9)?)
    }
    /// `most`: so groß kann der Block auf der Karte höchstens sein
    pub fn decode(data: &[u8], most: usize) -> Result<Self> {
        let b = zstd::decode_all(data).context("a block of a model is damaged")?;
        ensure!(b.len() >= HEAD, "a block of a model is damaged");
        let n: [usize; 5] =
            std::array::from_fn(|k| u32::from_le_bytes(b[k * 4..k * 4 + 4].try_into().unwrap()) as usize);
        ensure!(b.len() == HEAD + n[3] + n[4] + n[2] * 3 && n[1] <= most, "a block of a model is damaged");
        let (c, rest) = b[HEAD..].split_at(n[3]);
        let (v, t) = rest.split_at(n[4]);
        let clusters: Vec<PageCluster> = meshopt::decode_vertex_buffer(c, n[0])?;
        let wide: Vec<Wide> = meshopt::decode_vertex_buffer(v, n[1])?;
        let corners = wide
            .iter()
            .map(|w| {
                let [x, y, z] = [w.pos[0] & 0x1f_ffff, w.pos[1], w.pos[2]];
                let pos = [x | y << 21, y >> 11 | z << 10 | w.pos[0] & 1 << 31];
                Corner { pos, frame: w.frame, uv: w.uv, color: w.color }
            })
            .collect();
        let mut last = 0u8;
        let mut tris = vec![[0u8; 3]; n[2]];
        for (o, d) in tris.as_flattened_mut().iter_mut().zip(t) {
            last = last.wrapping_add(*d);
            *o = last;
        }
        let sum = clusters.iter().fold([0; 2], |s, c| [s[0] + c.verts(), s[1] + c.tris()]);
        ensure!(sum == [n[1], n[2]], "a block of a model is damaged");
        Ok(Self { clusters, corners, tris })
    }
}
