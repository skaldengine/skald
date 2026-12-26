use super::Cmd;
use crate::{net, tools};
use anyhow::Result;

pub(super) fn run(cmd: &Cmd) -> Option<Result<()>> {
    Some(match cmd {
        Cmd::Pack(o) => tools::pack::run(o),
        Cmd::Blender(o) => tools::blender::run(o),
        Cmd::Vscode(o) => tools::vscode::run(o),
        Cmd::MergeFile(o) if !o.install => tools::merge::run(o),
        Cmd::Directory(o) => net::directory(o),
        Cmd::Net(net::Cmd::Relay(o)) => net::relay(o),
        _ => return None,
    })
}
