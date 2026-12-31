import argparse, hashlib, json, os, re, shutil, subprocess, sys, tarfile, zipfile
from pathlib import Path

from whats_new import protocol, section

ROOT = Path(__file__).resolve().parents[2]
TAG = "nightly"
WANTED = {
    "skald-nightly-windows-x86_64.zip",
    "skald-nightly-linux-x86_64.tar.gz",
    "skald-server-windows-x86_64.exe",
    "skald-server-linux-x86_64",
    "skald-server-linux-aarch64",
}
FULL = ("Tests on Linux", "Tests on Windows", "Engine on Windows")
TEXT = Path(__file__).with_suffix(".md")
PLAYER = "2D games run in a browser: `skald play --web` tries it, `skald build --web` makes the page. It is a trial, \
needs a browser with WebGPU, and 3D games cannot do it yet."
NO_PLAYER = "The player for browsers is missing in this nightly, because it could not be built. `skald build --web` \
does not work with it."


def browser(file):
    if file.suffix == ".zip":
        with zipfile.ZipFile(file) as pack:
            names = pack.namelist()
    else:
        with tarfile.open(file) as pack:
            names = pack.getnames()
    return any(name.endswith("/player/web/player.json") for name in names)


def commit_of(file):
    name = "COMMIT.txt"
    if file.suffix == ".zip":
        with zipfile.ZipFile(file) as pack:
            return next(pack.read(n) for n in pack.namelist() if n.count("/") == 1 and n.endswith(name)).decode("utf8")
    with tarfile.open(file) as pack:
        return next(pack.extractfile(i).read() for i in pack if i.name.endswith("/" + name)).decode("utf8")


def tests(folder):
    file = folder / "forgiven.txt" if folder else None
    if not file or not file.is_file():
        return "Every test is green."
    names = ", ".join(f"`{line.split()[-1]}`" for line in file.read_text("utf8").splitlines())
    return (
        "Every test is green, except these, which are known to be too slow or unreliable on the machines of "
        f"GitHub: {names}."
    )


def call(*args, check=True):
    run = subprocess.run(args, cwd=ROOT, capture_output=True, text=True, encoding="utf8")
    if check and run.returncode:
        sys.exit(f"{' '.join(args[:4])} failed: {run.stderr.strip()}")
    return run.stdout.strip() if run.returncode == 0 else None


def published(repo):
    answer = call("gh", "api", f"repos/{repo}/git/ref/tags/{TAG}", check=False)
    return json.loads(answer)["object"]["sha"] if answer else None


def green(run, jobs, commit):
    ends = {job["name"]: job["conclusion"] for job in jobs}
    return run["head_sha"] == commit and run["event"] != "pull_request" and all(ends.get(j) == "success" for j in FULL)


def tested(repo, commit):
    here = f"repos/{repo}/actions"
    runs = call("gh", "api", f"{here}/workflows/full.yml/runs?head_sha={commit}&status=success", check=False)
    for run in json.loads(runs or "{}").get("workflow_runs", []):
        jobs = call("gh", "api", f"{here}/runs/{run['id']}/jobs?per_page=100", check=False)
        if green(run, json.loads(jobs or "{}").get("jobs", []), commit):
            return True
    return False


def plan(repo, commit, daily):
    changed = not daily or published(repo) != commit
    lines = f"build={str(changed).lower()}\ntested={str(tested(repo, commit)).lower()}\n"
    print(lines)
    Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf8").write(lines)


def gather(source, to, commit):
    to.mkdir(parents=True)
    for file in (f for f in source.rglob("*") if f.is_file()):
        shutil.copy2(file, to / re.sub(r"^skald-\d[^-]*(?:-(?!windows|linux)[^-]+)*-", "skald-nightly-", file.name))
    names = {f.name for f in to.iterdir()}
    if names != WANTED:
        sys.exit(f"Missing: {sorted(WANTED - names)}. Unexpected: {sorted(names - WANTED)}")
    for name in sorted(n for n in names if n.startswith("skald-nightly-")):
        if not (said := commit_of(to / name).strip()).endswith(f"commit {commit}"):
            sys.exit(f"{name} is not made from {commit}. It says: {said}")
    sums = [f"{hashlib.sha256((to / n).read_bytes()).hexdigest()}  {n}\n" for n in sorted(names)]
    (to / "SHA256SUMS").write_text("".join(sums), "utf8", newline="\n")


def publish(repo, commit, source, forgiven, dry):
    out = source.parent / "nightly"
    gather(source, out, commit)
    old = published(repo)
    since = f", [what is new](https://github.com/{repo}/compare/{old}...{commit})" if old and old != commit else ""
    date = call("git", "show", "-s", "--format=%cd", "--date=format:%Y-%m-%d", commit)
    note = out.with_suffix(".md")
    player = PLAYER if all(browser(out / n) for n in sorted(WANTED) if n.startswith("skald-nightly-")) else NO_PLAYER
    text = TEXT.read_text("utf8").format(
        repo=repo, short=commit[:9], commit=commit, date=date, since=since, tests=tests(forgiven), player=player,
        new=section(old, commit, repo), protocol=protocol(old, commit)
    )
    note.write_text(text, "utf8")
    print(note.read_text("utf8"), (out / "SHA256SUMS").read_text("utf8"), sep="\n")
    if dry:
        return
    here, title = ("--repo", repo), f"Nightly {date}"
    if call("gh", "release", "view", TAG, *here, check=False) is None:
        call("gh", "release", "create", TAG, *here, "--prerelease", "--latest=false", "--target", commit,
             "--title", title, "--notes-file", str(note))  # fmt: skip
    files = sorted(out.iterdir(), key=lambda f: f.name == "SHA256SUMS")
    call("gh", "release", "delete-asset", TAG, "SHA256SUMS", "--yes", *here, check=False)
    for file in files:
        call("gh", "release", "upload", TAG, str(file), "--clobber", *here)
    call("gh", "api", "-X", "PATCH", f"repos/{repo}/git/refs/tags/{TAG}", "-f", f"sha={commit}", "-F", "force=true")
    call("gh", "release", "edit", TAG, *here, "--prerelease", "--latest=false", "--title", title, "--notes-file",
         str(note))  # fmt: skip
    print(f"https://github.com/{repo}/releases/tag/{TAG}")


def main():
    ask = argparse.ArgumentParser(description="The one prerelease named nightly, which moves along")
    ask.add_argument("what", choices=("plan", "publish"))
    ask.add_argument("--daily", action="store_true", help="plan: only build when something has changed")
    ask.add_argument("--files", type=Path, help="publish: folder with the packed engines and servers")
    ask.add_argument("--forgiven", type=Path, help="publish: folder with forgiven.txt, if tests were forgiven")
    ask.add_argument("--dry", action="store_true", help="publish: only show it")
    args = ask.parse_args()
    repo, commit = os.environ["GITHUB_REPOSITORY"], os.environ["GITHUB_SHA"]
    if args.what == "plan":
        plan(repo, commit, args.daily)
    else:
        publish(repo, commit, args.files.resolve(), args.forgiven, args.dry)


if __name__ == "__main__":
    main()
