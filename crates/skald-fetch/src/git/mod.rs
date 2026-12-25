mod said;
mod work;
mod wrong;

pub(crate) use work::Work;

use crate::fail::{Code, Fail, Result, clean};
use skald_packages::{
    source::{At as Point, Origin},
    sum::Commit,
};
use std::{
    ffi::OsString,
    process::{Command, Stdio},
};

#[derive(Clone, Debug)]
pub struct Git {
    program: OsString,
    protocols: &'static str,
    pub(crate) hub: String,
    pub(crate) extra: Vec<(String, OsString)>,
}

impl Default for Git {
    fn default() -> Self {
        Self::new()
    }
}

impl Git {
    pub fn new() -> Self {
        Self::build("git", "https:ssh", "https://github.com")
    }
    #[cfg(feature = "trial")]
    pub fn trial(config: &std::path::Path) -> Self {
        let mut git = Self::build("git", "file:https:ssh", "https://github.com");
        git.extra.push(("GIT_CONFIG_NOSYSTEM".into(), "1".into()));
        git.extra.push(("GIT_CONFIG_GLOBAL".into(), config.into()));
        git
    }
    pub(crate) fn build(program: &str, protocols: &'static str, hub: &str) -> Self {
        Self { program: program.into(), protocols, hub: hub.into(), extra: vec![] }
    }
    pub(crate) fn is_there(&self) -> bool {
        let mut ask = Command::new(&self.program);
        quiet(ask.arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()));
        ask.status().is_ok_and(|s| s.success())
    }
    pub(crate) fn check(&self, address: &str) -> Result<()> {
        let rest = address.split_once("://").map_or("", |a| a.1);
        let host = rest.split('/').next().unwrap_or_default();
        let login = host.rsplit_once('@').is_some_and(|(user, _)| user.contains(':'));
        let local = self.protocols.split(':').any(|p| address.strip_prefix(p).is_some_and(|a| a.starts_with("://")));
        let known = local || address.starts_with("git@");
        let odd = |c: char| c.is_control() || c.is_whitespace() || "?#".contains(c);
        let odd = login || host.starts_with('-') || address.chars().any(odd);
        let https = address.starts_with("https://");
        if !known || odd || https && Origin::try_from(format!("git {address}")).is_err() {
            let text = format!(
                "'{}' is not an address for Git, it begins with https://, ssh:// or git@ and holds no password",
                clean(address)
            );
            return Err(Fail::new(Code::Address, text));
        }
        Ok(())
    }
}

pub(crate) fn check_point(at: &Point) -> Result<()> {
    let bad = |text: String| Err(Fail::new(Code::Content, text));
    match at {
        Point::Tag(tag) => {
            let odd = |c: char| c.is_control() || c.is_whitespace() || "~^:?*[\\".contains(c);
            if tag.is_empty() || tag.starts_with(['-', '/']) || tag.contains("..") || tag.chars().any(odd) {
                return bad(format!("'{}' cannot be the name of a tag", clean(tag)));
            }
        }
        Point::Rev(rev) => {
            if !(7..=64).contains(&rev.len()) || !rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
                let text = "a commit has 7 to 64 digits of 0-9 and a-f. For a name write tag instead of rev";
                return bad(format!("'{}' is no commit, {text}", clean(rev)));
            }
        }
    }
    Ok(())
}

pub(crate) fn whole(rev: &str) -> Option<Commit> {
    Commit::try_from(rev.to_string()).ok()
}

fn quiet(command: &mut Command) {
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(command, 0x0800_0000);
    #[cfg(not(windows))]
    let _ = command;
}
