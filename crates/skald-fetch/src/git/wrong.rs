use crate::fail::{Code, Fail, clean};
use std::io;

pub(super) fn explain(address: &str, wrong: &str) -> Fail {
    let address = clean(address);
    let line = wrong.lines().rev().find(|l| l.starts_with("fatal:")).or_else(|| wrong.lines().last());
    let line = clean(line.unwrap_or("it gives no reason"));
    let has = |parts: &[&str]| parts.iter().any(|p| wrong.contains(p));
    if has(&["could not read Username", "could not read Password", "Authentication failed", "Permission denied"]) {
        let text = format!(
            "Git may not read {address}: {line}. Log in once with 'git ls-remote {address}' in a terminal, or check \
             the address"
        );
        return Fail::new(Code::Login, text);
    }
    if has(&["couldn't find remote ref", "not our ref"]) {
        return Fail::new(Code::Gone, format!("{address} does not have what was asked for: {line}"));
    }
    if has(&["Could not resolve host", "Failed to connect", "Connection timed out", "Could not connect"]) {
        return Fail::new(Code::Offline, format!("{address} cannot be reached: {line}"));
    }
    Fail::new(Code::Git, format!("Git cannot load {address}: {line}"))
}

pub(super) fn no_git(e: &io::Error) -> Fail {
    Fail::new(Code::NoGit, format!("this package needs the program Git, which does not start: {e}. Install it first"))
}
