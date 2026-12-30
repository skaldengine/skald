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
mod rest;
mod scope;
mod spare;
mod stats;
mod steps;
mod tally;

pub use alloc::{Counting, held, seen as allocated};
pub use aside::{Aside, aside, aside_in_pieces, spare};
pub use budget::{Limits, Measured, Over, Table};
pub use clock::Clock;
pub use desk::Desk;
pub use gather::{chunks, chunks3, gather};
pub use history::{Entry, History};
pub use jobs::{alone, each, each_with, hands, is_serial, join, serial};
pub use lent::Lent;
pub use memory::{Ram, free, ram};
pub use names::name;
pub use rest::{count_pieces, in_pieces, one_by_one, rest, through, within};
pub use scope::{Part, Scope, begin, begin_as, end, end_into, enter, watching};
pub use spare::Spare;
pub use stats::{Series, Times};
pub use steps::Steps;
pub use tally::{Recent, Row, Tally};
pub use web_time::{Instant, SystemTime, UNIX_EPOCH};

#[macro_export]
macro_rules! part {
    ($name:expr) => {
        let _part = $crate::enter($name);
    };
}
