mod disk;
mod download;
mod fail;
pub mod free;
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
pub use list::{EXAMPLES as LIST_OF_EXAMPLES, List, Registry};
pub use loader::Loader;
pub use net::Net;
pub use store::Store;
pub use watch::{Progress, Stage, Watch};

pub const INDEX: &str = "https://skaldengine.github.io/packages/v1/index.json";
pub const EXAMPLES: &str = "https://skaldengine.github.io/packages/v1/examples.json";
