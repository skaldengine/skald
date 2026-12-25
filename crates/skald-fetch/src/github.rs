use crate::{
    fail::{Code, Fail, Result, clean},
    git::whole,
    net::Net,
};
use skald_packages::{source::At, sum::Commit};

pub(crate) struct Repo {
    base: String,
}

impl Repo {
    pub(crate) fn of(hub: &str, address: &str) -> Option<Self> {
        let rest = address.strip_prefix(hub)?.strip_prefix('/')?;
        let rest = rest.strip_suffix('/').unwrap_or(rest);
        let (owner, name) = rest.strip_suffix(".git").unwrap_or(rest).split_once('/')?;
        let good = |part: &str| {
            let usual = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
            !part.is_empty() && !part.starts_with('.') && part.bytes().all(usual)
        };
        (good(owner) && good(name)).then(|| Self { base: format!("{hub}/{owner}/{name}") })
    }
    pub(crate) fn commit(&self, net: &Net, at: &At) -> Result<Commit> {
        match at {
            At::Rev(rev) => whole(rev).ok_or_else(|| {
                let text = format!("without the program Git the commit '{}' has to be written whole", clean(rev));
                Fail::new(Code::NoGit, text)
            }),
            At::Tag(tag) => {
                let page = net.page(&format!("{}/info/refs?service=git-upload-pack", self.base), None, None)?;
                find(&page.bytes, tag)
                    .ok_or_else(|| Fail::new(Code::Gone, format!("{} has no tag '{}'", clean(&self.base), clean(tag))))
            }
        }
    }
    pub(crate) fn archive(&self, commit: &Commit) -> String {
        format!("{}/archive/{commit}.zip", self.base)
    }
}

pub(crate) fn find(refs: &[u8], tag: &str) -> Option<Commit> {
    let (plain, peeled) = (format!("refs/tags/{tag}"), format!("refs/tags/{tag}^{{}}"));
    let (mut rest, mut found) = (refs, None);
    while let Some((head, tail)) = rest.split_at_checked(4) {
        let length = usize::from_str_radix(std::str::from_utf8(head).ok()?, 16).ok()?;
        if length < 4 {
            rest = tail;
            continue;
        }
        let (line, next) = tail.split_at_checked(length - 4)?;
        rest = next;
        let line = line.split(|b| *b == 0).next().unwrap_or_default();
        let Some((commit, name)) = std::str::from_utf8(line).ok().and_then(|l| l.trim_end().split_once(' ')) else {
            continue;
        };
        if name == peeled {
            return whole(commit);
        }
        if name == plain {
            found = whole(commit);
        }
    }
    found
}
