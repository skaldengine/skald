use super::{
    super::{Deed, Net, Player, letters::Letter, stage::led},
    Call, Follow,
};
use skald_net::{
    conn::TALK,
    door::{clean, tidy},
    line::{SEC, Time},
    secret::Pair,
};

pub(super) const MOST: usize = 1 << 16;
const SIMS: usize = 4096;
const PATIENCE: Time = 2 * SEC;

impl Follow {
    pub(super) fn again(&mut self, now: Time) {
        self.mirror.reset();
        self.clock.reset();
        self.patience = now + PATIENCE;
    }
}
impl Net {
    pub(super) fn letter(&mut self, l: Letter) {
        let now = self.now;
        let Some(f) = self.role.follow() else { return };
        match l {
            Letter::Begin { session, epoch, scene, preload } => {
                if f.here == Some((session, epoch)) {
                    f.kinds.clear();
                    f.again(now);
                    f.next = None;
                    self.tell_ready();
                } else if plain(&scene) && preload.iter().all(|n| plain(n)) {
                    f.next = Some(Call { session, epoch, scene, preload });
                }
            }
            Letter::Roster(all) => {
                let old = std::mem::take(&mut self.players);
                self.players = (0..self.rules.seats()).map(|_| None).collect();
                for (k, name, bot, here, ping, rank) in all {
                    let Some(place) = self.players.get_mut(k) else { continue };
                    let was = old.get(k).cloned().flatten().unwrap_or_else(|| Player::new(""));
                    let name = tidy(&name);
                    *place = Some(Player { name, bot, here, ping: ping as f32, rank, ..was });
                }
                for (k, was) in old.into_iter().enumerate() {
                    match (was, self.players.get(k).and_then(Option::as_ref)) {
                        (None, Some(p)) => self.deeds.push(Deed::Player(k, true, p.serial)),
                        (Some(p), None) => {
                            self.deeds.push(Deed::Player(k, false, p.serial));
                            self.parted.push((k, p));
                        }
                        _ => {}
                    }
                }
            }
            Letter::Pings(all) => {
                for (k, ping) in all {
                    self.players.get_mut(k).into_iter().flatten().for_each(|p| p.ping = ping as f32);
                }
            }
            Letter::Kind(n, t) if n as usize == f.kinds.len() && f.kinds.len() < MOST => f.kinds.push(led(&t)),
            Letter::Gone(ids) => self.lost.extend(ids),
            Letter::Hurt(h) if f.hurts.len() + f.scars.len() < MOST => f.hurts.push(h),
            Letter::Felled(ids) => f.felled.extend(ids),
            Letter::Soil(s) if f.soil.len() < MOST => f.soil.push(s),
            Letter::Sim(b) if f.sims.len() < SIMS => f.sims.push(b),
            Letter::Say { message, at, args } => f.hold(at, now, Some(f.seat), message, args),
            Letter::Heir(h) => f.name_heir(h),
            Letter::Will(all) if f.succeeds => {
                f.door.peers = all.iter().map(|p| p.at).collect();
                f.peers = all;
            }
            Letter::Answer(t) => self.deeds.push(Deed::Answer(clean(t))),
            Letter::Order(_)
            | Letter::Will(_)
            | Letter::Able(_)
            | Letter::Hurt(_)
            | Letter::With(_)
            | Letter::Sim(_)
            | Letter::Soil(_) => {}
            Letter::Kind(..) | Letter::Ready { .. } | Letter::Round { .. } | Letter::Facts { .. } => {}
        }
    }
    pub(in crate::net) fn tell_ready(&mut self) {
        let plays = !self.me.is_some_and(|k| self.is_watcher(k));
        if let Some(f) = self.role.follow()
            && let (Some((_, epoch)), Some(c)) = (f.here, f.door.conn())
        {
            c.write(TALK, &Letter::Ready { epoch }.write(&self.rules));
            if self.rules.desc.hand_over && plays && !f.declines {
                let key = f.pair.get_or_insert_with(Pair::new).public;
                c.write(TALK, &Letter::Able(key).write(&self.rules));
            }
        }
    }
}
pub fn plain(t: &str) -> bool {
    crate::files::check_name(t).is_ok()
}
