//! Zerbrochenes auf der Leitung.
use crate::{net::stage::Name, world::Broken};
use glam::Vec3;
use skald_net::bits::{Bad, Got, Reader, Writer};

/// Etwas ist zerbrochen oder wieder ganz. `late`: schon vor einer Weile
#[derive(Clone, Debug, PartialEq)]
pub struct Hurt {
    pub name: Name,
    pub how: Broken,
    /// Ort und Stoß
    pub hit: Option<(Vec3, Vec3)>,
    pub late: bool,
}
impl Hurt {
    pub(super) fn write(&self, w: &mut Writer) {
        let (net, n) = match self.name {
            Name::Net(n) => (true, n as u32),
            Name::Scene(n) => (false, n),
        };
        w.bit(net);
        w.small(n);
        w.blob(&self.how.torn);
        w.small(self.how.open.len() as u32);
        let mut next = 0;
        for (k, level) in &self.how.open {
            w.small(k - next);
            w.put(*level as u32, 4);
            next = k + 1;
        }
        w.small(self.how.bare.len() as u32);
        next = 0;
        for k in &self.how.bare {
            w.small(k - next);
            next = k + 1;
        }
        w.bit(self.how.fallen);
        w.bit(self.late);
        w.bit(self.hit.is_some());
        let hit = self.hit.iter().flat_map(|h| [h.0, h.1]).flat_map(|v| v.to_array());
        hit.for_each(|v| w.float(v));
    }
    pub(super) fn read(r: &mut Reader) -> Got<Self> {
        let (net, n) = (r.bit()?, r.small()?);
        let name = if net { Name::Net(n as u16) } else { Name::Scene(n) };
        let torn = r.blob(1 << 14)?;
        let open = rising(r, |r, k| Ok((k, r.get(4)? as u8)))?;
        let bare = rising(r, |_, k| Ok(k))?;
        let how = Broken { torn, open, bare, fallen: r.bit()?, lies: vec![] };
        let late = r.bit()?;
        let hit = if r.bit()? { Some((vector(r)?, vector(r)?)) } else { None };
        Ok(Self { name, how, hit, late })
    }
}
/// Eine aufsteigende Liste, von der nur die Abstände geschickt wurden
fn rising<T>(r: &mut Reader, one: impl Fn(&mut Reader, u32) -> Got<T>) -> Got<Vec<T>> {
    let (mut all, mut next) = (vec![], 0u32);
    for _ in 0..r.small()? {
        let k = next.checked_add(r.small()?).filter(|k| *k < 1 << 20).ok_or(Bad("too far"))?;
        all.push(one(r, k)?);
        next = k + 1;
    }
    Ok(all)
}
fn vector(r: &mut Reader) -> Got<Vec3> {
    Ok(Vec3::new(r.float()?, r.float()?, r.float()?))
}
