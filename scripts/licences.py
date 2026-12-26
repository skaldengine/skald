import json, re, subprocess, sys
from pathlib import Path

TEXT = re.compile(r"^(licen[cs]e|copying|copyright|notice|unlicense)([-_.].*)?$", re.I)
CODE = {".rs", ".c", ".cpp", ".h", ".py", ".toml", ".json"}
LINE, THIN = "=" * 100, "-" * 100
APACHE = Path(__file__).resolve().parent.parent / "LICENSE"
MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit
persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""


def section(names, text):
    return f"\n{LINE}\n" + "\n".join(names) + f"\n{THIN}\n{text}\n"


def usual(package):
    allowed = re.split(r" OR |/", package["license"] or "")
    if "Apache-2.0" in allowed:
        return APACHE.read_text("utf8").strip()
    if "MIT" in allowed:
        people = ", ".join(re.sub(r"\s*<.*?>", "", a) for a in package["authors"])
        return f"Copyright (c) {people or 'the authors of ' + package['name']}\n\n{MIT}"
    return None


def crates(root, start="skald-cli", host=None, locked=True):
    if not host:
        host = subprocess.run(["rustc", "-vV"], check=True, capture_output=True, text=True).stdout
        host = re.search(r"host: (\S+)", host)[1]
    call = ["cargo", "metadata", "--format-version", "1", "--filter-platform", host, *["--locked"] * locked]
    r = subprocess.run(call, cwd=root, check=True, capture_output=True)
    m = json.loads(r.stdout)
    by_id, nodes = {p["id"]: p for p in m["packages"]}, {n["id"]: n for n in m["resolve"]["nodes"]}
    todo, seen = [p["id"] for p in m["packages"] if p["name"] == start], set()
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] != "dev" for k in d["dep_kinds"])]
    foreign = sorted((by_id[i] for i in seen if by_id[i]["source"]), key=lambda p: (p["name"], p["version"]))
    texts, rows = {}, []
    for p in foreign:
        name = f"{p['name']} {p['version']}"
        rows.append(f"{name}: {p['license'] or 'see its text'}, {p['repository'] or 'crates.io'}")
        home, own = Path(p["manifest_path"]).parent, False
        for f in sorted(home.rglob("*")):
            if TEXT.match(f.name) and f.suffix not in CODE and f.is_file() and len(f.relative_to(home).parts) < 5:
                text = f.read_text("utf8", errors="replace").replace("\r\n", "\n").strip()
                texts.setdefault(text, []).append(f"{name}, {f.relative_to(home).as_posix()}")
                own = True
        if not own and (text := usual(p)):
            texts.setdefault(text, []).append(f"{name}, which has no file of its own, the usual text of its licence")
    out = "Skald contains these packages from crates.io. Their licence texts follow below.\n\n" + "\n".join(rows) + "\n"
    return out + "".join(section(names, text) for text, names in texts.items())


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf8")
    print(crates(Path(__file__).resolve().parent.parent))
