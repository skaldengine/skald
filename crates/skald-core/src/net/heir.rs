//! Geht der Server, macht einer der Mitspieler weiter (`hand_over` in `net.toml`). Solange der Server da ist, bestimmt er
//! den Nachfolger, schickt ihm auch das Ferne und sagt allen, wo sie ihn finden. Ihr Geheimnis bleibt dasselbe, deshalb
//! bekommt dort jeder seinen Platz wieder.
use super::{
    Deed, Net, Orphan, Role, Serve,
    follow::Follow,
    letters::{Heir, Letter, Peer},
    serve::grace,
    stage::FINE,
};
use skald_net::{
    door::{Host, LEFT, Phase, Rules as House},
    relay::{Bridge, is_inside},
    secret::{handed, random},
};
use std::net::{IpAddr, SocketAddr};

/// Von wie weit her jemand unter dieser Adresse zu erreichen ist: vom selben Rechner, aus demselben Haus, von überall
fn reach(a: SocketAddr) -> u8 {
    match a.ip() {
        IpAddr::V4(i) if i.is_loopback() => 0,
        IpAddr::V4(i) if i.is_private() || i.is_link_local() => 1,
        // Im selben Raum bei einem Vermittler kommt jeder zu jedem
        _ if is_inside(a) => 3,
        _ => 2,
    }
}
impl Net {
    /// Beim Server, einmal in der Sekunde
    pub(super) fn choose_heir(&mut self) {
        // Eine Welt, die bleibt, bleibt auf ihrem Server
        if !self.rules.desc.hand_over || self.lasting.is_some() {
            return;
        }
        let most = self.rules.desc.players;
        let Some(s) = self.role.serve() else { return };
        let all: Vec<_> = s.door.guests().collect();
        // Wer es einmal ist, bleibt es
        let same = |h: &Heir| {
            let seat = &s.seats[h.seat];
            seat.ready && seat.able == Some(h.key) && all.iter().any(|g| (g.0, g.2) == (h.seat, h.at))
        };
        let heir = s.heir.filter(same).or_else(|| {
            let fit = all.iter().filter(|g| g.0 < most && s.seats[g.0].ready);
            let fit = fit.filter_map(|g| Some(Heir { seat: g.0, at: g.2, key: s.seats[g.0].able? }));
            let ping = |h: &Heir| self.players[h.seat].as_ref().map_or(f32::MAX, |p| p.ping);
            fit.min_by(|a, b| reach(b.at).cmp(&reach(a.at)).then(ping(a).total_cmp(&ping(b))))
        });
        if heir != s.heir {
            (s.heir, s.will) = (heir, None);
            s.seats.iter_mut().for_each(|s| s.heired = false);
        }
        let news = Letter::Heir(heir).write(&self.rules);
        for k in 0..s.seats.len() {
            let seat = &mut s.seats[k];
            seat.view.iter_mut().for_each(|v| v.whole = heir.is_some_and(|h| h.seat == k));
            if seat.ready && !std::mem::replace(&mut seat.heired, true) {
                s.write(k, &news);
            }
        }
        let Some(h) = heir else { return };
        let rest = all.into_iter().filter(|g| g.0 != h.seat);
        let will: Vec<_> = rest.map(|(seat, s, at)| Peer { seat, secret: handed(&s, &h.key), at }).collect();
        if s.will.as_ref() != Some(&will) {
            s.write(h.seat, &Letter::Will(will.clone()).write(&self.rules));
            s.will = Some(will);
        }
    }
    /// Beim Nachfolger: Der Server ist weg, ab jetzt lässt dieses Programm die anderen herein
    pub(super) fn succeed(&mut self) {
        let Role::Follow(f) = std::mem::replace(&mut self.role, Role::Alone) else { return };
        let Follow { door, mut line, kinds, pair, peers, here, mirror, .. } = *f;
        let (Some(pair), Some((session, epoch)), Some(me)) = (pair, here, self.me) else { return self.alone() };
        // Der Raum und sein Code bleiben
        line.room().into_iter().for_each(Bridge::lead);
        let (d, wish) = (&self.rules.desc, door.wish);
        let (locked, key) = (wish.password != [0; 32], pair.public);
        let mut door = Host::new(House {
            game: wish.game,
            version: wish.version,
            packs: wish.packs,
            players: d.players,
            watchers: d.players..self.rules.seats(),
            per_address: d.per_address,
            password: wish.password,
            // Karten kann hier niemand prüfen. Herein kommt dann nur, wer schon da war
            tokens: (!wish.token.is_empty()).then(random),
            rate: d.budget as f64 * 1200.0,
            grace: grace(d.grace),
            pair,
        });
        self.deeds.push(Deed::Takeover);
        // Zu finden ist es erst wieder, wenn das Skript es will
        self.lobby.shut = Some(self.about(self.game.clone(), locked, key));
        let mut stay = vec![];
        let here = self.locals();
        for k in 0..self.players.len() {
            let Some(p) = &mut self.players[k] else { continue };
            if k == me || p.bot || here.iter().any(|l| l.0 == k) {
                door.sit_at(k, &p.name, p.bot);
            } else if let Some(q) = peers.iter().find(|q| q.seat == k) {
                door.reserve(k, &p.name, q.secret, self.now);
                door.expected.push(q.at);
                p.here = false;
                stay.push(k);
            } else if let Some(p) = self.players[k].take() {
                self.deeds.push(Deed::Leave(k, LEFT.into(), p.serial));
                self.parted.push((k, p));
            }
        }
        let mut s = Serve::new(door, line);
        // Für die anderen geht dasselbe Spiel weiter
        (s.session, s.epoch) = (session, epoch);
        stay.into_iter().for_each(|k| s.seats[k].met = true);
        self.role = Role::Serve(Box::new(s));
        // Wer neben ihm sitzt, braucht keine Leitung mehr
        self.settle_mates();
        // Später als alles, was der alte Server noch verschickt hat
        self.stage.secs = mirror.newest as f64 / FINE + 1.0;
        self.orphan = Some(Orphan { kinds, heir: true });
        self.memory.hold(None);
        log::info!("net: the host left, this program goes on as the server");
    }
}
impl Follow {
    /// Der Server sagt, wer nach ihm kommt
    pub(super) fn name_heir(&mut self, h: Option<Heir>) {
        self.succeeds = h.is_some_and(|h| h.seat == self.seat && self.pair.as_ref().is_some_and(|p| p.public == h.key));
        self.door.wish.heir = h.filter(|_| !self.succeeds).map(|h| (h.at, h.key));
        if !self.succeeds {
            self.peers.clear();
            self.door.peers.clear();
        }
    }
    /// Ist es so weit? Entweder hat sich der Server verabschiedet, oder von zwei Seiten ist er nicht zu erreichen
    pub(super) fn is_called(&mut self) -> bool {
        let left = matches!(&self.door.phase, Phase::Over(why) if why == LEFT);
        let lost = self.door.called && self.door.conn().is_none();
        self.succeeds && self.here.is_some() && self.next.is_none() && (left || lost)
    }
}
