import json, os, re, time, urllib.request

from site_markdown import esc

HOME = "https://github.com/skaldengine"
ASK = "https://api.github.com/repos/skaldengine/{}/releases/latest"
MONTHS = "January February March April May June July August September October November December".split()
FILES = [
    ("hub", r"windows-x86_64-setup\.exe", "Skald Hub, setup", "Windows",
     "Installs Skald, and newer versions when you want them"),
    ("skald", r"windows-x86_64\.zip", "Skald, ZIP", "Windows",
     "The engine alone: unpack it and start <code>skald.exe</code>"),
    ("hub", r"linux-x86_64\.tar\.gz", "Skald Hub, tar.gz", "Linux", "The same Hub for Linux"),
    ("skald", r"linux-x86_64\.tar\.gz", "Skald, tar.gz", "Linux",
     'Early, nobody has run it with a real graphics card yet. <a href="docs/getting-started.html#on-linux">'
     "How to start</a>"),
]


def newest(name):
    asked = {"User-Agent": "website build", "Accept": "application/vnd.github+json"}
    if token := os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN"):
        asked["Authorization"] = f"Bearer {token}"
    for wait in (1, 3, 0):
        try:
            with urllib.request.urlopen(urllib.request.Request(ASK.format(name), headers=asked), timeout=10) as answer:
                told = json.load(answer)
            return {
                "version": told["tag_name"].removeprefix("v"),
                "day": told["published_at"][:10],
                "page": told["html_url"],
                "files": [(f["name"], f["size"], f["browser_download_url"]) for f in told["assets"]],
            }
        except (OSError, KeyError, ValueError) as e:
            why = e
            time.sleep(wait)
    print(f"::warning::The newest release of {name} is not known ({why}), the page names no version and no sizes")
    return None


def size(n):
    return f"{max(1, round(n / 1e6))} MB"


def day(text):
    y, m, d = map(int, text.split("-"))
    return f"{d} {MONTHS[m - 1]} {y}"


def table(known):
    rows, setup = "", f"{HOME}/hub/releases/latest"
    for repo, ending, name, system, note in FILES:
        release = known[repo]
        fits = [f for f in release["files"] if re.search(ending + "$", f[0])] if release else []
        _, many, link = fits[0] if fits else ("", 0, f"{HOME}/{repo}/releases/latest")
        if fits and ending.endswith("exe"):
            setup = link
        label = name.replace(",", f" {release['version']},", 1) if release else name
        rows += (
            f'<tr><td><a href="{esc(link)}">{label}</a><span>{note}</span></td>'
            f"<td>{system}</td><td>{size(many) if many else ''}</td></tr>\n"
        )
    head = "<tr><th>File</th><th>System</th><th>Size</th></tr>"
    return f'<table class="files">\n{head}\n{rows}</table>', setup


def words():
    known = {name: newest(name) for name in ("skald", "hub")}
    files, setup = table(known)
    engine = known["skald"]
    older = f'<a href="{HOME}/skald/releases">older versions and server programs</a>'
    return {
        "files": files,
        "download": setup,
        "version": engine["version"] if engine else "",
        "stage": f"Version {engine['version']}, an early alpha" if engine else "An early alpha",
        "released": f'Skald {engine["version"]} is from {day(engine["day"])}: <a href="{esc(engine["page"])}">'
        f"what changed</a>, {older}." if engine else f"On GitHub there are also {older}.",
    }
