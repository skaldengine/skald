//! Der Server einer solchen Runde: aufmachen, und bei einer Welt, die bleibt, neu starten.
use super::{Assets, Game, Line, Party, PartyOpts, RELAY, Result, SERVER, Time, net};
use crate::net::{Halt, HostOpts};
use skald_net::line::{Air, Quality};

/// Ein Spiel, dem andere beitreten können
pub(super) fn open(a: &Assets, o: &PartyOpts, air: &Air, now: Time) -> Result<Game> {
    let g = match &o.world {
        Some(d) => Game::lasting(a, Some(&o.scene), d)?,
        None => Game::new(a, &o.scene, Default::default())?,
    };
    {
        let mut n = net(&g)?.borrow_mut();
        n.set_time(now);
        let line: Option<Box<dyn Line>> = Some(Box::new(air.wire(SERVER.parse()?)));
        let (relay, direct) = (Some(RELAY.into()), Some(false));
        n.host(HostOpts { player: None, line, room: o.relay, relay, direct, ..Default::default() })?;
    }
    Ok(g)
}
impl Party {
    /// Der Server sichert, hört auf und fängt gleich wieder an. `crash`: Er kommt nicht mehr dazu
    pub fn restart(&mut self, a: &Assets, o: &PartyOpts, crash: bool) -> Result<()> {
        if crash {
            // Was er zum Abschied sagt, hört niemand. Erst wenn er weg ist, ist auch sein Ordner frei
            self.air.set(self.host.at, Quality { loss: 1.0, ..o.quality });
            self.host.game = Game::new(a, &o.scene, Default::default())?;
            self.air.set(self.host.at, o.quality);
        } else {
            self.host.game.close_world(Halt::Restart)?;
        }
        self.host.game = open(a, o, &self.air, self.now)?;
        self.trace.clear();
        Ok(())
    }
}
