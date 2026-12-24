//! Eine Figur etwas tun lassen, ohne die Animation zu nennen: ausweichen, zuschlagen, getroffen werden. Welche Aufnahme es
//! wird, entscheiden Weg, Stoß und Haltung (`anim/acts`), und ihr Weg wird so gebogen, dass sie genau ankommt.
use super::Char;
use crate::{
    anim::{
        ActDesc, Pick, Push, Want, choose,
        motion::{Warp, wrap_rad},
    },
    world::World,
};
use anyhow::{Context, Result, ensure};
use glam::{Quat, Vec3};
use skald_asset::motion::Spot;

/// Was die Bewegung leisten soll, in der Welt
#[derive(Clone, Debug, Default)]
pub struct Task {
    /// So weit und dorthin, Meter
    pub way: Option<Vec3>,
    /// Blickrichtung am Ende, Grad
    pub yaw: Option<f32>,
    /// Stoß, der sie trifft, als Geschwindigkeit in m/s, und wo
    pub push: Option<Vec3>,
    pub at: Option<Vec3>,
    /// So viel höher steht sie danach, Meter
    pub rise: Option<f32>,
    /// Bis zu diesem Ereignis soll sie dort sein
    pub until: Option<String>,
    /// In so vielen Sekunden
    pub within: Option<f32>,
    /// So weit darf der Weg der Aufnahme höchstens gebogen werden, Meter
    pub most: Option<f32>,
    pub fade: Option<f32>,
    pub speed: Option<f32>,
    pub hold: bool,
}
/// Was sie zuletzt so gespielt hat und warum
#[derive(Clone, Debug)]
pub struct Chosen {
    /// Was sie tun sollte
    pub what: String,
    pub clip: String,
    pub cost: f32,
    /// Die nächstbeste
    pub next: Option<(String, f32)>,
}
/// Winkel am Boden, 0 = nach vorn
fn heading(v: Vec3) -> f32 {
    (-v.x).atan2(-v.z)
}
impl Char {
    /// Meter in der Welt je Meter in einer Aufnahme
    fn span(&self, scale: f32) -> f32 {
        if self.anim.rig.human() { self.anim.rig.unit() * scale } else { scale }
    }
    /// Auf einem Knie nach einem Treffer
    pub fn kneels(&self) -> bool {
        self.anim.kneels() || self.anim.current().is_some_and(|c| self.acts.holds("knee", c.0))
    }
}

impl World {
    /// Alle Animationen, die für `name` infrage kommen, die beste zuerst. Gespielt wird nichts
    pub fn acts(&self, id: u32, name: &str, t: &Task) -> Result<(ActDesc, Vec<Pick>)> {
        let e = self.get(id).filter(|e| e.char.is_some()).context("only characters can act")?;
        let c = e.char.as_ref().unwrap();
        let (d, pool) = c.acts.pool(&c.clips, name);
        ensure!(
            !pool.is_empty(),
            "'{0}' has nothing to play for '{name}'. Name clips under [act.{name}] in characters/{0}.toml, or give clips \
             in anims/{1}.toml names with that word in them.",
            c.name,
            c.desc.anims
        );
        let here = Spot { pos: e.pos, yaw: c.yaw.to_radians() };
        let (u, back) = (c.span(e.scale.x).max(1e-3), here.turn().inverse());
        let push = t.push.filter(|p| p.with_y(0.0).length() > 1e-3).map(|p| Push {
            dir: (back * p).with_y(0.0).normalize_or(Vec3::Z),
            at: t.at.map(|at| back * (at - e.pos) / u),
            speed: p.length(),
        });
        let want = Want {
            way: t.way.map(|w| back * w / u),
            yaw: t.yaw.map(|y| wrap_rad(y.to_radians() - here.yaw)),
            push,
            rise: t.rise.map(|r| r / u),
            top: None,
            until: t.until.as_deref(),
            now: c.anim.bearing(here, e.scale.x, self.dt),
            last: c.last_act.as_ref().map(|a| a.clip.as_str()),
        };
        let all = choose(pool, &want, c.anim.rig.human());
        let until = t.until.as_deref().unwrap_or("");
        ensure!(!all.is_empty(), "No animation of '{}' for '{name}' has an event '{until}'.", c.name);
        Ok((d, all))
    }
    /// Die beste davon spielen. Gibt ihren Namen und ihre Dauer zurück
    pub fn act(&mut self, id: u32, name: &str, t: &Task) -> Result<(String, f32)> {
        let (d, mut all) = self.acts(id, name, t)?;
        let next = all.get(1).map(|p| (p.clip.name.clone(), p.cost));
        let Pick { clip, start, cost } = all.swap_remove(0);
        let e = self.get_mut(id).context("only characters can act")?;
        let (at, scale) = (e.pos, e.scale.x);
        let c = e.char.as_mut().context("only characters can act")?;
        let until = t.until.as_ref().and_then(|n| clip.events.iter().find(|e| e.name == *n));
        let until = until.map_or(clip.len, |e| e.t).max(start + 0.01);
        let speed = t.speed.unwrap_or(1.0);
        c.anim.play(clip.clone(), t.fade.unwrap_or(d.fade), speed, start, t.hold);
        if t.way.is_some() || t.yaw.is_some() {
            let own = clip.travel(start, until);
            let turn = Quat::from_rotation_y(c.yaw.to_radians());
            let way = t.way.unwrap_or_else(|| turn * own.pos * c.span(scale));
            // Fehlt eine Aufnahme für genau diese Richtung, dreht sich die Figur ein Stück mit
            let off = match t.way {
                Some(w) if own.pos.length() > 0.2 && w.with_y(0.0).length() > 0.1 => {
                    let most = d.swing.to_radians();
                    wrap_rad(heading(turn.inverse() * w) - heading(own.pos)).clamp(-most, most)
                }
                _ => 0.0,
            };
            let turns = clip.bones.as_ref().is_none_or(|b| b.turn) && off.abs() > 0.02;
            let yaw = t.yaw.map(f32::to_radians).or(turns.then(|| c.yaw.to_radians() + own.yaw + off));
            let most = t.most.unwrap_or(1.5);
            c.anim.warp = Some(Warp { to: at + way.with_y(0.0), yaw, from: start, until, most, paid: Vec3::ZERO });
        }
        if let Some(s) = t.within {
            c.anim.arrive(until, s);
        }
        c.last_act = Some(Chosen { what: name.into(), clip: clip.name.clone(), cost, next });
        let left = c.anim.left().unwrap_or((clip.len - start) / speed.max(0.01));
        Ok((clip.name.clone(), left))
    }
}
