mod disk;
mod download;
mod fail;
mod git;
mod github;
mod list;
mod loader;
mod login;
mod net;
mod store;
mod unpack;
mod watch;

#[cfg(test)]
mod tests;

pub use fail::{Code, Fail, Result};
pub use git::Git;
pub use list::{List, Registry};
pub use loader::{Loader, SumOf};
pub use net::Net;
pub use store::Store;
pub use unpack::allowed;
pub use watch::{Progress, Stage, Watch};

pub const INDEX: &str = "https://skaldengine.github.io/packages/v1/index.json";
