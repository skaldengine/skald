//! Arbeit des Prozessors: messen, wo sie bleibt, sie auf Kerne verteilen und aufpassen, dass sie nicht wächst.
//! Weiß nichts von Spielen. Alles hier kostet so gut wie nichts, solange niemand hinsieht.
mod alloc;
mod aside;
mod budget;
mod clock;
mod desk;
mod gather;
mod history;
mod jobs;
pub mod lanes;
mod lent;
mod memory;
mod names;
mod scope;
mod spare;
mod stats;
mod tally;

pub use alloc::{Counting, held, seen as allocated};
pub use aside::{Aside, aside, spare};
pub use budget::{Limits, Measured, Over, Table};
pub use clock::Clock;
pub use desk::Desk;
pub use gather::{chunks, chunks3, gather};
pub use history::{Entry, History};
pub use jobs::{alone, each, each_with, hands, is_serial, join, serial};
pub use lent::Lent;
pub use memory::{Ram, free, ram};
pub use names::name;
pub use scope::{Part, Scope, begin, begin_as, end, end_into, enter, watching};
pub use spare::Spare;
pub use stats::{Series, Times};
pub use tally::{Recent, Row, Tally};
pub use web_time::{Instant, SystemTime, UNIX_EPOCH};

/// Den Rest dieses Blocks unter einem Namen messen: `part!("physics")`. Auf Threads, die niemand beobachtet, ein Vergleich
#[macro_export]
macro_rules! part {
    ($name:expr) => {
        let _part = $crate::enter($name);
    };
}
