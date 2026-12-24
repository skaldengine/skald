//! Mitspieler und ihre Eingaben: aus Tastatur und Kamera ein gerundeter Knopfdruck, der auf jeder Seite dasselbe heißt.
use super::{Deed, Net, Rank, Role, Spot};
use crate::{
    input::{Bits, Input},
    world::World,
};
use glam::{Quat, Vec3};
use skald_net::{
    door::Who,
    line::{SEC, Time},
    share::Press,
};
use skald_render::Camera;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

#[derive(Clone, Debug, Default)]
pub struct Player {
    /// Unterscheidet Leute, die nacheinander auf demselben Platz sitzen
    pub serial: u32,
    pub name: String,
    pub bot: bool,
    /// Ist die Leitung da?
    pub here: bool,
    /// Millisekunden
    pub ping: f32,
    pub figure: Option<u32>,
    /// Was er gerade drückt
    pub now: Press,
    pub last_down: Bits,
    /// Vom Skript verbraucht: für diese Eingabe, für dieses Bild
    pub used: Bits,
    pub spent: Bits,
    /// In diesem Bild gedrückt, mit welcher Eingabe auch immer
    pub fresh: Bits,
    /// Er sieht, was dieses Ding sieht, und erfährt, was dessen Besitzer erfährt. Geht seiner Figur vor: Sie ist gefallen
    pub watching: Option<u32>,
    /// Vor ihm ist nichts verborgen
    pub sees_all: bool,
    /// Seine Stimme ist hier nicht zu hören, und vom Server aus nirgends
    pub muted: bool,
    pub rank: Rank,
    /// Unter dieser Nummer kennt ihn ein Server mit einer bleibenden Welt, sonst niemand
    pub who: Option<Who>,
    /// Nur beim Server: was Skripte über ihn behalten wollen und wo er beim letzten Besuch zuletzt stand
    pub kept: serde_json::Value,
    pub last: Option<Spot>,
    /// Bis hierher ist seine Zeit in dieser Welt schon gezählt
    pub since: Time,
}
impl Player {
    pub fn new(name: &str) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        Self { name: name.into(), here: true, serial: NEXT.fetch_add(1, Relaxed), ..Default::default() }
    }
    /// Durch wessen Augen er sieht
    pub fn eyes(&self) -> Option<u32> {
        self.watching.or(self.figure)
    }
    /// Nächste Eingabe
    pub fn turn(&mut self, p: Press) {
        (self.last_down, self.used) = (self.now.down, 0);
        self.now = p;
        self.fresh |= p.down & !self.last_down;
    }
    /// `moving`: Es geht um die Eingabe, die gerade gegangen wird, sonst um das ganze Bild
    pub fn pressed(&self, b: Bits, moving: bool) -> bool {
        let new = if moving { self.now.down & !self.last_down & !self.used } else { self.fresh & !self.spent };
        new & b != 0
    }
    /// Gilt für den Rest des Bildes als nicht gedrückt
    pub fn consume(&mut self, b: Bits) {
        self.used |= b;
        self.spent |= b;
    }
    pub fn mv(&self) -> [f32; 2] {
        self.now.mv.map(|v| v as f32 / 127.0)
    }
    /// Drehung in diesem Bild, Grad
    pub fn look(&self) -> [f32; 2] {
        self.now.look.map(|v| v as f32 / 100.0)
    }
    pub fn yaw(&self) -> f32 {
        self.now.yaw as f32 * 360.0 / 65536.0
    }
    /// Wohin seine Kamera blickt
    pub fn dir(&self) -> Vec3 {
        let pitch = (self.now.pitch as f32 / 100.0).to_radians();
        Quat::from_rotation_y(self.yaw().to_radians()) * Quat::from_rotation_x(pitch) * Vec3::NEG_Z
    }
}
/// `dt`: Sekunden der Spielzeit
pub fn press(i: &Input, dt: f32, cam: &Camera) -> Press {
    let d = (cam.target - cam.pos).normalize_or(Vec3::NEG_Z);
    let yaw = f32::atan2(-d.x, -d.z).to_degrees().rem_euclid(360.0);
    let part = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8;
    let cents = |v: f32| (v * 100.0).round().clamp(-32000.0, 32000.0) as i16;
    Press {
        dt: Press::units(dt),
        mv: [part(i.mv.x), part(i.mv.y)],
        look: [cents(i.look.x), cents(i.look.y)],
        yaw: (yaw / 360.0 * 65536.0).round() as u32 as u16,
        pitch: cents(d.y.clamp(-1.0, 1.0).asin().to_degrees()),
        down: i.down,
        pull: i.pull.map(|p| (p.clamp(0.0, 1.0) * 255.0).round() as u8),
        wheel: (i.wheel * 8.0).round().clamp(-127.0, 127.0) as i8,
        pad: i.pad,
        ..Default::default()
    }
}

impl Net {
    /// Die Mitspieler
    pub fn seats(&self) -> impl Iterator<Item = (usize, &Player)> {
        self.crowd().take_while(|p| !self.is_watcher(p.0))
    }
    /// Alle, auch wer nur zusieht
    pub fn crowd(&self) -> impl Iterator<Item = (usize, &Player)> {
        self.players.iter().enumerate().filter_map(|(k, p)| Some((k, p.as_ref()?)))
    }
    /// Sieht nur zu, wer auf diesem Platz sitzt?
    pub fn is_watcher(&self, k: usize) -> bool {
        k >= self.rules.desc.players
    }
    /// Der mit dieser Nummer, auch wenn er in diesem Bild ging
    pub fn known(&self, k: usize, serial: u32) -> Option<&Player> {
        let now = self.players.get(k)?.as_ref().filter(|p| p.serial == serial);
        now.or_else(|| self.parted.iter().find(|p| p.1.serial == serial).map(|p| &p.1))
    }
    /// Wer ging, nimmt seine Figur mit, falls das Skript nichts anderes wollte
    pub(super) fn bury(&mut self, w: &mut World) {
        if self.leads() {
            let all = self.parted.iter_mut().filter_map(|p| p.1.figure.take());
            all.for_each(|e| w.remove(e));
        }
    }
    /// Hier spielt niemand mehr mit, dieses Spiel ist nur noch Server
    pub(super) fn vacate(&mut self) {
        let old = self.me.take().unwrap_or(0);
        let comes = |d: &Deed| matches!(d, Deed::Join(k) if *k == old);
        if let Some(p) = self.players[old].take() {
            // Kennt ihn das Skript schon, etwa aus `net.players`, muss es auch erfahren, dass er geht
            if p.figure.is_some() || !self.deeds.iter().any(comes) {
                self.deeds.push(Deed::Leave(old, "nobody plays here".into(), p.serial));
            }
            self.parted.push((old, p));
        }
        self.deeds.retain(|d| !comes(d));
    }
    /// Einen Mitspieler, den das Skript lenkt, auf den nächsten freien Platz setzen
    pub fn add_bot(&mut self, name: &str) -> Option<usize> {
        // Von hinten, Menschen kommen von vorn
        let mut free = (0..self.rules.desc.players).rev().filter(|k| self.players[*k].is_none());
        let k = match &mut self.role {
            Role::Serve(s) => free.find(|k| s.door.sit_at(*k, name, true))?,
            Role::Follow(_) => return None,
            _ => free.next()?,
        };
        self.players[k] = Some(Player { bot: true, ..Player::new(name) });
        self.deeds.push(Deed::Join(k));
        self.tell_roster();
        Some(k)
    }
    /// Einen Spieler hinauswerfen. `ban`: So viele Sekunden kommt von seiner Adresse niemand mehr herein
    pub fn kick(&mut self, k: usize, why: &str, ban: f64) {
        let now = self.now;
        if ban > 0.0 {
            self.bar_seat(k, ban, why);
        }
        if ban > 0.0
            && let Some(d) = self.door()
        {
            d.ban(k, (ban.min(1e10) * SEC as f64) as Time, now);
        }
        match &mut self.role {
            Role::Serve(s) => s.door.kick(k, &format!("kicked: {why}"), &mut *s.line, now),
            Role::Roll(r) if self.players[k].as_ref().is_some_and(|p| !p.bot) => r.kick(k, why, now),
            _ => {
                if let Some(p) = self.players.get_mut(k).and_then(Option::take) {
                    self.deeds.push(Deed::Leave(k, format!("kicked: {why}"), p.serial));
                    self.parted.push((k, p));
                    self.mates.list.retain(|_, m| m.seat != Some(k));
                }
            }
        }
    }
    /// Wessen Figur ist das?
    pub fn player_of(&self, ent: u32) -> Option<usize> {
        self.seats().find(|p| p.1.figure == Some(ent)).map(|p| p.0)
    }
    /// Einem Spieler eine Figur geben, nur auf der Seite, die entscheidet
    pub fn embody(&mut self, w: &mut World, k: usize, ent: Option<u32>) -> Result<(), String> {
        if !self.leads() {
            return Err("only the server can give a player a figure".into());
        }
        if let Some(l) =
            self.players[k].as_mut().and_then(|p| p.figure.take()).and_then(|e| self.stage.live.get_mut(&e))
        {
            (l.owner, l.figure) = (None, false);
        }
        let Some(ent) = ent else { return Ok(()) };
        if self.is_watcher(k) {
            return Err("somebody who only watches has no figure, use p.watching".into());
        }
        let Some(l) = self.stage.meet(w, ent) else {
            return Err("the figure of a player has to match a [thing.…] in net.toml, otherwise nobody sees it".into());
        };
        (l.owner, l.figure) = (Some(k), true);
        if let Some(p) = &mut self.players[k] {
            // Wer wieder selbst spielt, sieht mit eigenen Augen
            (p.figure, p.watching) = (Some(ent), None);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_view_survives() {
        for (x, y, z) in [(1.0, 0.3, -2.0), (-3.0, -1.0, 0.1), (0.0, 0.0, 1.0), (0.2, 4.0, 0.1)] {
            let d = Vec3::new(x, y, z).normalize();
            let cam = Camera { pos: Vec3::ONE, target: Vec3::ONE + d, ..Default::default() };
            let p = Player { now: press(&Input::default(), 0.016, &cam), ..Default::default() };
            assert!(p.dir().distance(d) < 0.001, "{d} {}", p.dir());
        }
    }
}
