use anyhow::{Context, Result, anyhow, bail};
use std::{
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

const FOREIGN: [&str; 9] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_NAMESPACE",
    "GIT_PREFIX",
    "GIT_LITERAL_PATHSPECS",
];
const RULES: [&str; 6] = [
    "core.autocrlf=input",
    "core.fsmonitor=false",
    "core.safecrlf=false",
    "color.ui=false",
    "diff.relative=false",
    "user.useConfigOnly=true",
];
const MISSING: &str =
    "Git is not installed, and versions need it. Get it from https://git-scm.com, then start Skald again";

pub struct Git {
    pub dir: PathBuf,
}
impl Git {
    pub fn at(dir: &Path) -> Self {
        Self { dir: dir.into() }
    }
    pub fn installed() -> bool {
        let mut c = Command::new("git");
        quiet(&mut c);
        c.arg("--version").stdin(Stdio::null()).output().is_ok_and(|o| o.status.success())
    }
    pub fn ask(&self, args: &[&str], input: &str) -> Result<Output> {
        let mut c = Command::new("git");
        for name in FOREIGN {
            c.env_remove(name);
        }
        for rule in RULES {
            c.args(["-c", rule]);
        }
        c.args(["--no-pager", "--no-optional-locks"]).args(args).current_dir(&self.dir);
        c.env("GIT_TERMINAL_PROMPT", "0").env("GIT_EDITOR", "true").env("LC_ALL", "C.UTF-8");
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        quiet(&mut c);
        let mut child = c.spawn().map_err(|e| match e.kind() {
            ErrorKind::NotFound if self.dir.is_dir() => anyhow!(MISSING),
            _ => anyhow!("Git does not start in {}: {e}", self.dir.display()),
        })?;
        let mut to = child.stdin.take().context("Git takes no input")?;
        std::thread::scope(|s| {
            s.spawn(move || to.write_all(input.as_bytes()).ok());
            child.wait_with_output().context("Git ended without an answer")
        })
    }
    pub fn bytes(&self, args: &[&str], input: &str) -> Result<Vec<u8>> {
        fine(self.ask(args, input)?)
    }
    pub fn text(&self, args: &[&str]) -> Result<String> {
        Ok(String::from_utf8_lossy(&self.bytes(args, "")?).into_owned())
    }
    pub fn yes(&self, args: &[&str]) -> Result<bool> {
        Ok(self.ask(args, "")?.status.success())
    }
}

pub fn fine(out: Output) -> Result<Vec<u8>> {
    if !out.status.success() {
        bail!(explain(&String::from_utf8_lossy(&out.stderr), &String::from_utf8_lossy(&out.stdout)));
    }
    Ok(out.stdout)
}
fn explain(wrong: &str, said: &str) -> String {
    if wrong.contains("dubious ownership") {
        return "this folder belongs to another user of this computer, so Git leaves it alone. Copy the game into a \
                folder of your own"
            .into();
    }
    if wrong.contains("index.lock") {
        return "another program uses Git in this folder at this moment. Try again when it is done".into();
    }
    let all = if wrong.trim().is_empty() { said } else { wrong };
    let lines: Vec<&str> = all.lines().filter(|l| !l.trim().is_empty() && !l.starts_with("hint:")).collect();
    let from = lines.iter().position(|l| l.starts_with("fatal:") || l.starts_with("error:")).unwrap_or(0);
    let short = lines[from.min(lines.len())..].iter().take(4).map(|l| l.trim()).collect::<Vec<_>>().join(". ");
    if short.is_empty() { "Git failed and gives no reason".into() } else { format!("Git says: {short}") }
}

#[cfg(windows)]
fn quiet(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    c.creation_flags(0x0800_0000);
}
#[cfg(not(windows))]
fn quiet(_: &mut Command) {}

#[test]
fn what_git_says_becomes_one_sentence() {
    assert_eq!(explain("hint: a\nwarning: b\nfatal: no\n", ""), "Git says: fatal: no");
    assert_eq!(explain("", "nothing to commit\n"), "Git says: nothing to commit");
    assert!(explain("fatal: Unable to create 'x/index.lock': File exists.", "").starts_with("another program"));
    assert_eq!(explain("", " \n"), "Git failed and gives no reason");
}
