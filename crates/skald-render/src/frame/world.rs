//! Die Raytracing-Welt: Netze der Figuren nachführen, dann alle Dinge eintragen. Steht alles still, bleibt sie, wie sie
//! ist, bewegt sich wenig, wird sie nur angepasst.
use super::{
    Mirror,
    figures::Skins,
    rays::{MAX_CLEAR, MAX_RAYS, Rays},
};
use crate::res::Resources;
use anyhow::Result;
use skald_gpu::{Accel, Buffer, Cmd, Gpu, TlasInstance};
use std::{ops::Range, sync::Arc};

/// So oft nacheinander wird eine Welt höchstens angepasst: Mit jedem Mal liegen ihre Kästen etwas schlechter
const REFITS: u32 = 16;
/// Und nur, solange sich höchstens einer von so vielen Einträgen bewegt hat
const FEW: usize = 8;
/// So viele Einträge fasst die Liste auf der Karte mindestens
const LEAST: usize = 256;

/// Zwischenspeicher für die Netze der Figuren: am Anfang, und so viel höchstens, damit alle auf einmal hineinpassen
const SCRATCH: [u64; 2] = [4 << 20, 64 << 20];

/// Zwischenspeicher für diese Netze: für alle zusammen, solange das nicht zu viel wird, sonst in mehreren Schüben. Das
/// größte muss immer hinein
fn scratch(all: impl Iterator<Item = u64>) -> u64 {
    let (sum, most) = all.fold((0, 0), |(s, m), n: u64| (s + n + 256, m.max(n + 256)));
    match sum {
        0 => 0,
        // In großen Schritten, damit er nicht mit jeder neuen Figur neu entsteht
        n => n.next_power_of_two().min(SCRATCH[1]).max(most),
    }
}
/// Das Netz der Figur `s` für die Strahlen, fein oder grob
fn mesh(res: &Resources, s: u32, near: bool) -> &Accel {
    let k = &res.skinned[s as usize];
    let found = if near { &k.near } else { &k.far };
    found.as_ref().unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Stay,
    Refit,
    Build,
}
/// Was hat sich gegenüber `old` getan? `parts`: Stücke von `new`, die anders sind. `meshes`: Seither entstand oder änderte
/// sich ein Netz. `refits`: So oft wurde seit dem letzten Bau angepasst. `exact`: Das Bild darf nicht davon abhängen, was
/// vorher war
fn way(
    (old, new): (&[TlasInstance], &[TlasInstance]),
    parts: &[Range<usize>],
    meshes: bool,
    refits: u32,
    exact: bool,
) -> Way {
    if old.len() == new.len() && parts.is_empty() && !meshes && !(exact && refits > 0) {
        return Way::Stay;
    }
    let few = || parts.iter().map(|p| p.len()).sum::<usize>() * FEW <= new.len();
    let same = || parts.iter().flat_map(|p| p.clone()).all(|k| old[k].is_same(&new[k]));
    if exact || refits >= REFITS || old.len() != new.len() || !few() || !same() { Way::Build } else { Way::Refit }
}

/// Eine Welt mit der Liste, aus der sie entsteht
struct Side {
    accel: Arc<Accel>,
    scratch: Buffer,
    list: Option<Buffer>,
    card: Mirror<TlasInstance>,
    /// Stand der Welt und aller Netze, als sie zuletzt dran war
    turns: u64,
    meshes: u64,
    refits: u32,
}
impl Side {
    fn new(gpu: &Gpu, name: &str, accel: Arc<Accel>) -> Result<Self> {
        let scratch = gpu.gpu_buffer(name, accel.scratch + 256)?;
        let card = Mirror::default();
        Ok(Self { accel, scratch, list: None, card, turns: 0, meshes: 0, refits: 0 })
    }
    fn make_room(&mut self, gpu: &Gpu, len: usize) -> Result<()> {
        let need = (len.next_power_of_two().max(LEAST) * size_of::<TlasInstance>()) as u64;
        if self.list.as_ref().is_none_or(|b| b.size < need) {
            self.list = Some(gpu.gpu_buffer("ray world list", need)?);
            self.card.forget();
        }
        Ok(())
    }
    /// Geänderte Einträge hinauf. Rückgabe: was danach mit der Welt zu tun ist
    fn send(&mut self, cmd: &Cmd, all: &[TlasInstance], exact: bool) -> Way {
        let Some(list) = &self.list else { return Way::Stay };
        let (parts, meshes) = (self.card.news(all), cmd.gpu.meshes_built());
        // Ein anderes Bild trug inzwischen seine Dinge ein, oder das letzte ging nie ab
        let mine = self.card.is_there() && self.accel.turns() == self.turns;
        let way = match mine {
            true => way((self.card.old(), all), &parts, meshes != self.meshes, self.refits, exact),
            false => Way::Build,
        };
        // Auch ohne Stücke: Fiel nur hinten etwas weg, ist die Liste jetzt kürzer
        self.card.send(cmd, list, all, &parts);
        self.meshes = meshes;
        way
    }
    fn build(&mut self, cmd: &Cmd, way: Way) {
        let Some(list) = self.list.as_ref().filter(|_| way != Way::Stay) else { return };
        let refit = way == Way::Refit;
        cmd.build_tlas_from(&self.accel, &self.scratch, (list.addr, self.card.old().len() as u32), refit);
        self.refits = if refit { self.refits + 1 } else { 0 };
        self.turns = self.accel.turns();
    }
}

pub struct World {
    all: Side,
    /// Nur das Durchsichtige: So kostet die Frage, was das Licht unterwegs einfärbt, fast nichts
    clear: Side,
    blas_scratch: Buffer,
}

impl World {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        Ok(Self {
            all: Side::new(gpu, "tlas scratch", gpu.world(MAX_RAYS as u32)?)?,
            clear: Side::new(gpu, "glass scratch", Arc::new(gpu.moving_tlas(MAX_CLEAR as u32)?))?,
            blas_scratch: gpu.gpu_buffer("blas scratch", SCRATCH[0])?,
        })
    }

    /// Adresse der Welt des Durchsichtigen
    pub fn clear(&self) -> u64 {
        self.clear.accel.addr
    }
    /// Beim nächsten Mal entsteht alles neu
    pub fn forget(&mut self) {
        self.all.card.forget();
        self.clear.card.forget();
    }

    /// Platz für alle Einträge, und Zwischenspeicher für die Netze der Figuren
    pub fn make_room(&mut self, gpu: &Gpu, res: &Resources, skins: &Skins, all: &Rays) -> Result<()> {
        let need = scratch(skins.iter().filter(|(_, p)| p.build).map(|(&s, p)| mesh(res, s, p.near).scratch));
        if self.blas_scratch.size < need {
            self.blas_scratch = gpu.gpu_buffer("blas scratch", need)?;
        }
        self.all.make_room(gpu, all.all.len())?;
        self.clear.make_room(gpu, all.clear.len())
    }

    /// `all`: Einträge aller Dinge, siehe `rays.rs`. `n`: Nummer des Bildes. `exact`: Es steht für sich allein
    pub fn record(&mut self, cmd: &Cmd, res: &Resources, skins: &Skins, all: &Rays, n: u64, exact: bool) {
        self.figures(cmd, res, skins, n);
        cmd.barrier();
        let first = self.all.send(cmd, &all.all, exact);
        let second = if all.clear.is_empty() { Way::Stay } else { self.clear.send(cmd, &all.clear, exact) };
        cmd.barrier();
        self.all.build(cmd, first);
        self.clear.build(cmd, second);
        cmd.gpu.world_checked();
        cmd.barrier();
    }

    /// Reihum neu bauen, dazwischen nur anpassen
    fn figures(&self, cmd: &Cmd, res: &Resources, skins: &Skins, n: u64) {
        let all: Vec<_> = skins
            .iter()
            .filter(|(_, p)| p.build)
            .map(|(&s, p)| {
                let k = &res.skinned[s as usize];
                let full = k.fresh || !k.built[p.near as usize] || (n as usize + s as usize * 3) % 8 == 0;
                (mesh(res, s, p.near), res.skin_geo(k.mesh, !p.near, p.at), full)
            })
            .collect();
        cmd.build_dynamic(&all, &self.blas_scratch);
    }
}

#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;
    fn at(x: f32, blas: u64) -> TlasInstance {
        let mut m = [0.0; 12];
        m[3] = x;
        TlasInstance::new(m, 7, 1, blas, false)
    }
    #[test]
    fn a_world_is_only_touched_when_something_changed() {
        let old = vec![at(0.0, 1); 20];
        let mut new = old.clone();
        assert_eq!(way((&old, &new), &[], false, 3, false), Way::Stay);
        assert_eq!(way((&old, &new), &[], true, 3, false), Way::Refit, "a character moved inside its mesh");
        assert_eq!(way((&old, &new), &[], true, REFITS, false), Way::Build);
        assert_eq!(way((&old, &new), &[], false, 3, true), Way::Build, "a picture that stands alone");
        assert_eq!(way((&old, &new), &[], false, 0, true), Way::Stay);
        new[4] = at(2.0, 1);
        assert_eq!(way((&old, &new), &[4..5, 9..10], false, 0, false), Way::Refit);
        assert_eq!(way((&old, &new), &[4..9], false, 0, false), Way::Build, "too many");
        new[4] = at(0.0, 2);
        assert_eq!(way((&old, &new), &[4..5, 9..10], false, 0, false), Way::Build, "another mesh");
        assert_eq!(way((&old[..19], &new), &[4..5, 19..20], false, 0, false), Way::Build, "one more");
        assert_eq!(way((&old, &old[..19]), &[], false, 0, false), Way::Build, "the last one is gone");
    }
    #[test]
    fn all_characters_fit_at_once_until_that_takes_too_much() {
        let mb = 1u64 << 20;
        assert_eq!(scratch([].into_iter()), 0);
        assert_eq!(scratch([3 * mb, 2 * mb].into_iter()), 8 * mb);
        assert_eq!(scratch([mb; 200].into_iter()), SCRATCH[1]);
        assert_eq!(scratch([mb, 90 * mb].into_iter()), 90 * mb + 256);
    }
}
