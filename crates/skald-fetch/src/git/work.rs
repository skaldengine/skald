use super::{Git, check_point, quiet, said::Said, whole, wrong};
use crate::{
    fail::{At, Code, Fail, Result, clean},
    watch::{Stage, Watch, tell},
};
use skald_packages::{source::At as Point, sum::Commit};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const WANTED: &str = "refs/skald/wanted";
const LONGEST: Duration = Duration::from_secs(20 * 60);
const FOREIGN: [&str; 9] = [
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_NAMESPACE",
    "GIT_SHALLOW_FILE",
    "GIT_CONFIG",
    "SSH_ASKPASS",
];
const RAW: &str = "* -text !eol !crlf !ident !filter !working-tree-encoding !export-ignore !export-subst\n";
const SSH: &str = "ssh -o BatchMode=yes -o ConnectTimeout=15 -o ServerAliveInterval=15";

pub(crate) struct Work<'a> {
    pub git: &'a Git,
    pub address: &'a str,
    pub dir: &'a Path,
    pub watch: Watch<'a>,
}

impl Work<'_> {
    pub(crate) fn archive(&self, at: &Point, zip: &Path) -> Result<Commit> {
        self.git.check(self.address)?;
        check_point(at)?;
        let repo = self.repo();
        let long = matches!(at, Point::Rev(rev) if rev.len() == 64);
        let format = if long { "--object-format=sha256" } else { "--object-format=sha1" };
        fs::create_dir_all(self.dir).at(self.dir)?;
        self.run(&["init", "--quiet", "--bare", "--template=", format, "--", &repo.to_string_lossy()], false)?;
        let commit = match at {
            Point::Tag(tag) => {
                self.fetch(&[&format!("refs/tags/{tag}:{WANTED}")], true)?;
                self.resolve(WANTED)?
            }
            Point::Rev(rev) => self.commit(rev)?,
        };
        let commit = whole(&commit)
            .ok_or_else(|| Fail::new(Code::Git, format!("Git finds no commit in {}", clean(self.address))))?;
        let rules = repo.join("info");
        fs::create_dir_all(&rules).at(&rules)?;
        fs::write(rules.join("attributes"), RAW).at(&rules)?;
        let to = format!("--output={}", zip.display());
        self.run(&["archive", "--format=zip", &to, &commit.to_string()], true)?;
        Ok(commit)
    }
    fn repo(&self) -> PathBuf {
        self.dir.join("repo")
    }
    fn commit(&self, rev: &str) -> Result<String> {
        if whole(rev).is_some() && self.fetch(&[&format!("{rev}:{WANTED}")], true).is_ok() {
            return self.resolve(rev);
        }
        tell(self.watch, Stage::Loading, 0, 0)?;
        self.fetch(&["+refs/heads/*:refs/skald/heads/*", "+refs/tags/*:refs/skald/tags/*"], false)?;
        self.resolve(rev)
    }
    fn fetch(&self, what: &[&str], shallow: bool) -> Result<()> {
        let mut args = vec!["fetch", "--quiet", "--no-tags", "--no-recurse-submodules", "--no-auto-gc"];
        if shallow {
            args.push("--depth=1");
        }
        args.extend(["--", self.address]);
        args.extend(what);
        self.run(&args, true).map(drop)
    }
    fn resolve(&self, name: &str) -> Result<String> {
        let found = self.run(&["rev-parse", "--verify", "--quiet", &format!("{name}^{{commit}}")], true);
        found.map(|text| text.trim().to_string()).map_err(|e| match e.code {
            Code::Git => {
                let text = format!("{} has no commit '{}'", clean(self.address), clean(name));
                Fail::new(Code::Gone, text)
            }
            _ => e,
        })
    }
    fn command(&self, args: &[&str], in_repo: bool) -> Command {
        let mut command = Command::new(&self.git.program);
        command.envs(self.git.extra.iter().map(|(k, v)| (k, v)));
        FOREIGN.iter().for_each(|name| {
            command.env_remove(name);
        });
        let nowhere = self.dir.join("nowhere").display().to_string();
        for (name, value) in [
            ("core.hooksPath", nowhere.as_str()),
            ("core.attributesFile", nowhere.as_str()),
            ("core.askPass", ""),
            ("core.autocrlf", "false"),
            ("core.eol", "lf"),
            ("core.fsmonitor", "false"),
            ("fetch.recurseSubmodules", "false"),
            ("gc.auto", "0"),
            ("maintenance.auto", "false"),
        ] {
            command.arg("-c").arg(format!("{name}={value}"));
        }
        if in_repo {
            command.arg(format!("--git-dir={}", self.repo().display()));
        }
        command
            .args(args)
            .current_dir(self.dir)
            .env_remove("GIT_DIR")
            .env("GIT_ALLOW_PROTOCOL", self.git.protocols)
            .env("GIT_ASKPASS", "")
            .env("GIT_ATTR_NOSYSTEM", "1")
            .env("GIT_HTTP_LOW_SPEED_LIMIT", "1000")
            .env("GIT_HTTP_LOW_SPEED_TIME", "30")
            .env("GIT_LFS_SKIP_SMUDGE", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GCM_INTERACTIVE", "never")
            .env("SSH_ASKPASS_REQUIRE", "never")
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        quiet(&mut command);
        command
    }
    fn run(&self, args: &[&str], in_repo: bool) -> Result<String> {
        let mut command = self.command(args, in_repo);
        if args[0] == "fetch" && !self.has_own_ssh() {
            command.env("GIT_SSH_COMMAND", SSH);
        }
        let mut child = command.spawn().map_err(|e| wrong::no_git(&e))?;
        let (said, bad) = (Said::of(child.stdout.take()), Said::of(child.stderr.take()));
        let good = self.wait(&mut child)?;
        let (said, bad) = (said.text(), bad.text());
        if good { Ok(said) } else { Err(wrong::explain(self.address, &bad)) }
    }
    fn has_own_ssh(&self) -> bool {
        let own = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty());
        own("GIT_SSH_COMMAND") || own("GIT_SSH") || {
            let mut ask = self.command(&["config", "--get", "core.sshCommand"], true);
            ask.output().is_ok_and(|o| o.status.success() && !o.stdout.is_empty())
        }
    }
    fn wait(&self, child: &mut Child) -> Result<bool> {
        let started = Instant::now();
        loop {
            if let Some(status) = child.try_wait().at(self.dir)? {
                return Ok(status.success());
            }
            let late = if started.elapsed() > LONGEST {
                Err(Fail::new(Code::Offline, format!("{} takes too long, Git was stopped", clean(self.address))))
            } else {
                tell(self.watch, Stage::Loading, 0, 0)
            };
            if let Err(e) = late {
                child.kill().ok();
                child.wait().ok();
                return Err(e);
            }
            std::thread::sleep(Duration::from_millis(30));
        }
    }
}
