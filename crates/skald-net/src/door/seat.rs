//! Ein Platz: bleibt eine Weile frei gehalten, wenn die Leitung abreißt.
use crate::{conn::Conn, line::Time};
use std::net::SocketAddr;

pub(super) struct Seat {
    pub name: String,
    /// Aus der Eintrittskarte
    pub note: String,
    /// Wer ihn kennt, bekommt den Platz zurück
    pub secret: [u8; 16],
    /// `None`: hier am Rechner, oder die Leitung ist gerade weg
    pub line: Option<(SocketAddr, Conn)>,
    pub local: bool,
    /// Lenkt ein Skript. Er macht Platz, wenn sonst keiner mehr frei ist
    pub bot: bool,
    pub gone: Time,
    /// Verstöße, klingen mit der Zeit ab
    pub strikes: f32,
    /// Pakete in dieser Sekunde
    pub flood: (Time, u32),
}
/// Mehr Pakete in einer Sekunde liest der Server von niemandem
const FLOOD: u32 = 500;
impl Seat {
    /// Darf noch eines gelesen werden?
    pub fn admit(&mut self, now: Time) -> bool {
        let second = now / crate::line::SEC;
        if self.flood.0 != second {
            self.flood = (second, 0);
        }
        self.flood.1 += 1;
        self.flood.1 <= FLOOD
    }
}
/// Zählt Anfragen je Adresse und insgesamt. Vergisst jede Sekunde alles
#[derive(Default)]
pub(super) struct Gate {
    second: Time,
    all: u32,
    each: std::collections::HashMap<std::net::IpAddr, u32>,
}
impl Gate {
    pub fn pass(&mut self, from: SocketAddr, now: Time, each: u32, all: u32) -> bool {
        let second = now / crate::line::SEC;
        if self.second != second {
            (self.second, self.all) = (second, 0);
            self.each.clear();
        }
        self.all += 1;
        if self.all > all {
            return false;
        }
        let n = self.each.entry(from.ip()).or_default();
        *n += 1;
        *n <= each
    }
}
