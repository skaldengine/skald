//! Durch einen Raum bei einem Vermittler spielen, statt über die Adresse des Gastgebers. Nichts davon geschieht von
//! selbst: Erst wer einen Raum öffnet oder einen Code eingibt, spricht mit dem Vermittler.
use super::{Deed, Net, Role, open::local_only};
use anyhow::{Context, Result, bail, ensure};
use skald_net::relay::{Bridge, Code, PORT};
use std::net::{SocketAddr, ToSocketAddrs};

impl Net {
    /// Der Raum, in dem dieses Spiel sitzt
    pub(super) fn room(&mut self) -> Option<&mut Bridge> {
        match &mut self.role {
            Role::Alone => None,
            Role::Serve(s) => s.line.room(),
            Role::Follow(f) => f.line.room(),
            Role::Roll(r) => r.room(),
        }
    }
    /// Sein Code, so wie andere ihn eintippen. `None`: kein Raum, oder der Vermittler hat noch nicht geantwortet
    pub fn room_code(&mut self) -> Option<String> {
        let code = self.room()?.code()?;
        Some(self.spelled(code))
    }
    fn spelled(&self, code: Code) -> String {
        // Wer `net.toml` hat, kennt den Vermittler von dort schon
        self.lobby.relay.as_ref().map_or_else(|| code.to_string(), |r| format!("{code}@{r}"))
    }
    /// Vermittler für einen eigenen Raum. `local`: Das Spiel ist nur für diesen Rechner
    pub(super) fn relay_for(&mut self, relay: Option<String>, local: bool) -> Result<SocketAddr> {
        let at = self.relay_named(relay)?;
        ensure!(
            !local || at.ip().is_loopback() || self.is_simulated(),
            "a game only for this computer cannot use the relay {at}, leave out --local"
        );
        Ok(at)
    }
    /// Ist das, was jemand eintippte, ein Code? Dann auch sein Vermittler. `CODE` oder `CODE@vermittler`
    pub(super) fn room_of(&mut self, text: &str, relay: Option<String>) -> Result<Option<(Code, SocketAddr)>> {
        let (code, own) = text.split_once('@').map_or((text, None), |(c, r)| (c, Some(r.trim().to_string())));
        let code = match Code::read(code) {
            Some(c) => c.context("this room code has a typing error, compare it once more")?,
            None if own.is_some() => bail!("'{text}': the part before the @ has to be a room code like K7M2-PX9Q-R4TB"),
            None => return Ok(None),
        };
        Ok(Some((code, self.relay_named(own.or(relay))?)))
    }
    fn relay_named(&mut self, other: Option<String>) -> Result<SocketAddr> {
        let usual = self.rules.desc.relay.trim();
        let other = other.map(|r| r.trim().to_string()).filter(|r| !r.is_empty() && r != usual);
        let name = other.as_deref().unwrap_or(usual);
        ensure!(
            !name.is_empty(),
            "a room needs a relay: write relay = \"address\" into net.toml, or name one with --relay. \
             'skald net relay' runs your own"
        );
        let full = if name.contains(':') { name.to_string() } else { format!("{name}:{PORT}") };
        let mut all = full.to_socket_addrs().with_context(|| format!("the relay '{name}' cannot be found"))?;
        let at = all.find(SocketAddr::is_ipv4).with_context(|| format!("the relay '{name}' has no IPv4 address"))?;
        ensure!(
            !local_only() || at.ip().is_loopback() || self.is_simulated(),
            "SKALD_NET=local is set, so only a relay on this computer is possible, not '{name}'"
        );
        self.lobby.relay = other;
        Ok(at)
    }
    /// Dem Skript sagen, was aus dem Raum wurde
    pub(super) fn watch_room(&mut self) {
        let Some(r) = self.room() else {
            self.lobby.room = (None, None);
            return;
        };
        let new = (r.code(), r.fault());
        // Solange der Vermittler nur kurz schweigt, gilt das Alte
        if new == (None, None) || new == self.lobby.room {
            return;
        }
        self.lobby.room = new;
        let (code, why) = (new.0.map(|c| self.spelled(c)), new.1.map(String::from));
        // Wer beitreten will und nicht kann, erfährt es mit `closed`
        if code.is_none() && self.door().is_none() {
            return;
        }
        match (&code, &why) {
            (Some(c), _) => log::info!("The room is open. Others join with the code {c}"),
            (_, Some(w)) => log::warn!("There is no room: {w}"),
            _ => {}
        }
        self.deeds.push(Deed::Room(code, why));
    }
}
