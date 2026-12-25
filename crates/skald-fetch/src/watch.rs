use crate::fail::{Code, Fail, Result};
use std::ops::ControlFlow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Waiting,
    Loading,
    Checking,
    Unpacking,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub stage: Stage,
    pub done: u64,
    pub total: u64,
}

pub type Watch<'a> = &'a dyn Fn(Progress) -> ControlFlow<()>;

pub(crate) fn tell(watch: Watch, stage: Stage, done: u64, total: u64) -> Result<()> {
    if watch(Progress { stage, done, total }).is_break() {
        return Err(Fail::new(Code::Stopped, "stopped, nothing was changed"));
    }
    Ok(())
}
