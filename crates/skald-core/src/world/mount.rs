//! Wer auf einem Tier oder in einem Ding sitzt, und wie er dorthin kommt.
use super::Char;
use crate::anim::{Reins, SeatDesc};
use glam::Vec3;

/// Aufsteigen, reiten, absteigen
#[derive(Clone, Copy, Debug)]
pub struct Mount {
    /// Das Tier
    pub on: u32,
    /// 0 = steht daneben, 1 = sitzt. `rate`: Änderung je Sekunde, beim Absteigen negativ
    pub k: f32,
    pub rate: f32,
    /// Auf- und Absteigen: −1 links, 1 rechts
    pub side: f32,
    /// Standort neben dem Tier in dessen Achsen und die Drehung gegen das Tier in Grad
    pub from: Vec3,
    pub turn: f32,
    /// Beim Absteigen: wo er landet
    pub place: Option<Vec3>,
    /// Sitzt in einem Ding, etwa einem Auto, statt auf einem Tier
    pub chair: Option<Chair>,
    pub reins: Reins,
}
impl Char {
    /// Knochen des Sattels und wo er daran liegt: aus `[beast.seat]`, bei freien Körpern aus `[seat]`
    pub fn saddle(&self) -> Option<(usize, &SeatDesc)> {
        let rig = &self.anim.rig;
        if let Some(p) = &rig.beast {
            return p.seat.as_ref().map(|(b, d)| (*b, d));
        }
        let d = self.desc.seat.as_ref()?;
        Some((rig.bone(&d.bone)?, d))
    }
    /// Wohin der Leib an seinem Sattel zeigt, Grad. Ein freier Körper hat keine Blickrichtung, er folgt seiner Linie
    pub fn course(&self) -> f32 {
        let Some((b, _)) = self.saddle().filter(|_| self.anim.rig.free.is_some()) else { return self.yaw };
        let d = self.anim.global[b].0 * Vec3::NEG_Z;
        (-d.x).atan2(-d.z).to_degrees()
    }
}
/// Ein Sitz, in den Achsen des Dings
#[derive(Clone, Copy, Debug)]
pub struct Chair {
    /// Sitzfläche, und wohin er blickt, in Grad
    pub at: Vec3,
    pub yaw: f32,
    /// Füße: so weit vor und unter der Sitzfläche
    pub legs: [f32; 2],
    /// Wo er beim Aussteigen steht. Die Seite kann ein Skript umkehren
    pub out: Vec3,
    /// Beide Hände an der Waffe, die in diese Richtung der Welt zeigt. Sonst liegen sie am Lenkrad
    pub aim: Option<Vec3>,
    pub wheel: Wheel,
}
/// Woran die Hände lenken
#[derive(Clone, Copy, Debug, Default)]
pub enum Wheel {
    /// Am Lenkrad des Autos, wenn der Sitz dahinter liegt
    #[default]
    Own,
    None,
    /// Mitte in den Achsen des Dings, Neigung in Grad, Radius bis zur Mitte des Kranzes und der des Kranzes
    At {
        at: Vec3,
        tilt: f32,
        radius: f32,
        round: f32,
    },
}
