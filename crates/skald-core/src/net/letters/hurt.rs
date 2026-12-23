//! Zerbrochenes auf der Leitung.
use crate::{net::stage::Name, world::Broken};
use glam::Vec3;
use skald_net::bits::{Got, Reader, Writer};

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
        w.bit(self.how.fallen);
        w.bit(self.late);
        w.bit(self.hit.is_some());
        let hit = self.hit.iter().flat_map(|h| [h.0, h.1]).flat_map(|v| v.to_array());
        hit.for_each(|v| w.float(v));
    }
    pub(super) fn read(r: &mut Reader) -> Got<Self> {
        let (net, n) = (r.bit()?, r.small()?);
        let name = if net { Name::Net(n as u16) } else { Name::Scene(n) };
        let how = Broken { torn: r.blob(1 << 14)?, fallen: r.bit()? };
        let late = r.bit()?;
        let hit = if r.bit()? { Some((vector(r)?, vector(r)?)) } else { None };
        Ok(Self { name, how, hit, late })
    }
}
fn vector(r: &mut Reader) -> Got<Vec3> {
    Ok(Vec3::new(r.float()?, r.float()?, r.float()?))
}
