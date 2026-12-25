mod alloc;
mod budget;
mod clock;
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
pub use budget::{Limits, Measured, Over, Table};
pub use clock::Clock;
pub use gather::{chunks, chunks3, gather};
pub use history::{Entry, History};
pub use jobs::{each, each_with, hands, is_serial, join, serial};
pub use lent::Lent;
pub use memory::{Ram, free, ram};
pub use names::name;
pub use scope::{Part, Scope, begin, begin_as, end, end_into, enter, watching};
pub use spare::Spare;
pub use stats::{Series, Times};
pub use tally::{Recent, Row, Tally};

#[macro_export]
macro_rules! part {
    ($name:expr) => {
        let _part = $crate::enter($name);
    };
}
