//! Kacheln neben dem Spiel: Einige Threads rechnen sie aus, einer bringt sie in Bündeln auf die Karte.
use super::{
    crew::{fetch, humble},
    pack::{self, Shape, Tris},
    slots::{Slot, Slots},
};
use crate::{gpu_types::MeshGpu, res::GpuMesh};
use anyhow::Result;
use bytemuck::Zeroable;
use glam::Vec3;
use skald_asset::{MeshInfo, Vertex};
use skald_gpu::{BlasGeo, Buffer, Gpu, Loader};
use skald_land::{
    Dug, Land,
    tile::{Key, QUADS, Tile, Topology},
};
use std::{
    collections::{HashSet, VecDeque},
    sync::{
        Arc, Condvar, Mutex,
        mpsc::{Receiver, Sender, SyncSender, channel, sync_channel},
    },
    thread::JoinHandle,
    time::Duration,
};

/// So viele gehen höchstens zusammen auf die Karte
const BUNDLE: usize = 16;

pub struct Done {
    pub key: Key,
    pub mesh: GpuMesh,
    pub slot: usize,
    /// Tiefste und höchste Stelle
    pub y: [f32; 2],
    /// Nach welcher Änderung des Bodens sie gerechnet ist, siehe [`Hands::dig`]
    pub turn: u64,
}
#[derive(Default)]
struct Desk {
    /// Was im Spiel gegraben ist, und die wievielte Änderung das war
    dug: Option<Arc<Dug>>,
    turn: u64,
    open: VecDeque<Key>,
    /// Begonnen und noch nicht abgeholt
    busy: HashSet<Key>,
    calm: bool,
    stop: bool,
}
type Shared = Arc<(Mutex<Desk>, Condvar)>;
/// Fertig gerechnet: Kachel, ihre Bytes, Dreiecke, wenn sie eigene braucht, und [`Done::turn`]
type Made = (Tile, Vec<u8>, Option<(Topology, Tris)>, u64);

pub struct Hands {
    desk: Shared,
    rx: Receiver<Result<Vec<Done>>>,
    all: Vec<JoinHandle<()>>,
    gpu: Arc<Gpu>,
}
impl Hands {
    pub fn new(gpu: &Arc<Gpu>, land: &Arc<Land>, top: u8) -> Result<(Self, Arc<Slots>)> {
        let desk = Shared::default();
        let mut l = Loader::new(gpu)?;
        let slots = Arc::new(Slots::new(&mut l)?);
        let (give, take) = sync_channel::<Made>(BUNDLE * 2);
        let (tx, rx) = channel();
        let n = std::thread::available_parallelism().map_or(4, |n| n.get());
        let mut all = vec![];
        for k in 0..(n / 3).clamp(2, 6) {
            let (desk, land, slots, give) = (desk.clone(), land.clone(), slots.clone(), give.clone());
            let work = move || compute(&desk, &land, &slots, &give, top);
            all.push(std::thread::Builder::new().name(format!("land {k}")).spawn(work)?);
        }
        let (d, s, cell) = (desk.clone(), slots.clone(), land.desc.cell);
        let work = move || upload(&d, &s, l, &take, &tx, cell);
        all.push(std::thread::Builder::new().name("land upload".into()).spawn(work)?);
        Ok((Self { desk, rx, all, gpu: gpu.clone() }, slots))
    }
    /// Alles, was jetzt fehlt, das Wichtigste zuerst. Ersetzt die letzte Liste
    pub fn wish(&self, want: &[Key]) {
        let mut d = self.desk.0.lock().unwrap();
        d.open = want.iter().filter(|k| !d.busy.contains(k)).copied().collect();
        self.desk.1.notify_all();
    }
    /// Ab jetzt sieht der Boden so aus. Was schon begonnen ist, kommt noch nach dem alten
    pub fn dig(&self, dug: Option<Arc<Dug>>, turn: u64) {
        let mut d = self.desk.0.lock().unwrap();
        (d.dug, d.turn) = (dug, turn);
    }
    pub fn calm(&self, on: bool) {
        self.desk.0.lock().unwrap().calm = on;
    }
    pub fn take(&self, wait: Duration) -> Option<Result<Vec<Done>>> {
        let r = fetch(&self.rx, wait)?;
        if let Ok(v) = &r {
            let mut d = self.desk.0.lock().unwrap();
            for t in v {
                d.busy.remove(&t.key);
            }
        }
        Some(r)
    }
}
impl Drop for Hands {
    fn drop(&mut self) {
        {
            let mut d = self.desk.0.lock().unwrap();
            d.stop = true;
            d.open.clear();
        }
        self.desk.1.notify_all();
        self.all.drain(..).for_each(|h| drop(h.join()));
        // Was noch unterwegs war, sah nie ein Bild
        while let Ok(Ok(v)) = self.rx.try_recv() {
            v.into_iter().for_each(|d| d.mesh.scrap(&self.gpu));
        }
    }
}

fn compute(desk: &Shared, land: &Land, slots: &Slots, give: &SyncSender<Made>, top: u8) {
    humble();
    loop {
        let (key, dug, turn) = {
            let mut d = desk.0.lock().unwrap();
            loop {
                if d.stop {
                    return;
                }
                if let Some(k) = d.open.pop_front() {
                    d.busy.insert(k);
                    break (k, d.dug.clone(), d.turn);
                }
                d = desk.1.wait(d).unwrap();
            }
        };
        let t = land.tile_dug(key, key.level >= top, dug.as_deref());
        let own = pack::own(&t).map(|o| {
            let tris = pack::tris(&o, true);
            (o, tris)
        });
        let data = pack::tile(&t, land.desc.cell, own.as_ref().map_or(&slots.topo, |o| &o.0));
        if give.send((t, data, own, turn)).is_err() {
            return;
        }
    }
}
fn upload(
    desk: &Shared,
    slots: &Slots,
    mut l: Loader,
    take: &Receiver<Made>,
    tx: &Sender<Result<Vec<Done>>>,
    cell: f32,
) {
    humble();
    l.what = "land".into();
    while let Ok(first) = take.recv() {
        let mut all = vec![first];
        while all.len() < BUNDLE
            && let Ok(t) = take.try_recv()
        {
            all.push(t);
        }
        l.calm = desk.0.lock().unwrap().calm;
        let made = ready(&mut l, slots, &all, cell);
        if made.is_err() {
            // Sonst gälten sie für immer als begonnen und kämen nie wieder an die Reihe
            let mut d = desk.0.lock().unwrap();
            for t in &all {
                d.busy.remove(&t.0.key);
            }
        }
        if tx.send(made).is_err() {
            return;
        }
    }
}
/// Ein Bündel auf die Karte bringen, samt Netzen für Strahlen
fn ready(l: &mut Loader, slots: &Slots, all: &[Made], cell: f32) -> Result<Vec<Done>> {
    let places: Vec<Slot> = all.iter().map(|_| slots.take()).collect::<Result<_>>()?;
    let own: Vec<Option<Buffer>> = all
        .iter()
        .map(|t| t.2.as_ref().map(|o| l.buffer("land hole", &o.1.data)).transpose())
        .collect::<Result<_>>()?;
    let parts: Vec<_> = all.iter().zip(&places).map(|(t, s)| (s.buf, s.at, &t.1[..])).collect();
    l.fill(&parts)?;
    let meshes: Vec<GpuMesh> = all
        .iter()
        .zip(&places)
        .zip(own)
        .map(|((t, s), own)| {
            let (topo, tris) = t.2.as_ref().map_or((&slots.topo, &slots.tris), |o| (&o.0, &o.1));
            mesh(&t.0, s, own, topo, tris, slots.addr(), cell)
        })
        .collect();
    let geos: Vec<_> = meshes.iter().map(geo).collect();
    let blas = l.blas(&geos)?;
    Ok(meshes
        .into_iter()
        .zip(blas)
        .zip(all.iter().zip(&places))
        .map(|((mut mesh, b), (t, s))| {
            mesh.blas = Some(b);
            Done { key: t.0.key, mesh, slot: s.nr, y: [t.0.lo, t.0.hi], turn: t.3 }
        })
        .collect())
}
fn geo(m: &GpuMesh) -> BlasGeo {
    BlasGeo {
        vertices: m.gpu.verts,
        stride: size_of::<Vertex>() as u64,
        vertex_count: m.vertex_count,
        indices: m.gpu.rt_idx,
        tris: m.rt_all,
        once: false,
        opaque: true,
    }
}
/// `own`: Dreiecke dieser einen Kachel, sonst liegen sie ab `shared`
fn mesh(t: &Tile, s: &Slot, own: Option<Buffer>, topo: &Topology, tris: &Tris, shared: u64, cell: f32) -> GpuMesh {
    let edge = t.key.cell(cell) * QUADS as f32;
    let (min, max) = (Vec3::new(0.0, t.lo, 0.0), Vec3::new(edge, t.hi, edge));
    let (center, radius) = ((min + max) * 0.5, min.distance(max) * 0.5 + t.error);
    let n = topo.clusters.len();
    let Shape { clusters, nodes, .. } = pack::shape(n);
    let base = own.as_ref().map_or(shared, |b| b.addr);
    let gpu = MeshGpu {
        verts: s.addr,
        clusters: s.addr + clusters,
        data: s.addr + clusters,
        nodes: s.addr + nodes,
        cverts: base + tris.off[0],
        ctris: base + tris.off[1],
        rt_idx: base + tris.off[2],
        rt_mat: base + tris.off[3],
        materials: base + tris.off[3],
        sphere: [center.x, center.y, center.z, radius],
        node_count: pack::nodes(n) as u32,
        rt_error: t.error,
        ..MeshGpu::zeroed()
    };
    let info = MeshInfo::ground(center, radius, [min, max], t.error);
    let mut m = GpuMesh::bare(info, gpu);
    m.buf = own;
    (m.vertex_count, m.rt_all, m.depth) = (pack::VERTS as u32, tris.rt, 1);
    m.tris = topo.tris.len();
    m
}
