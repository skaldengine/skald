"""The licence texts of all Rust crates in the engine, for scripts/pack_engine.py.
Print them: python scripts/licences.py"""

import json, re, subprocess, sys
from pathlib import Path

TEXT = re.compile(r"^(licen[cs]e|copying|copyright|notice|unlicense)([-_.].*)?$", re.I)
CODE = {".rs", ".c", ".cpp", ".h", ".py", ".toml", ".json"}


def crates(root):
    host = subprocess.run(["rustc", "-vV"], check=True, capture_output=True, text=True).stdout
    host = re.search(r"host: (\S+)", host)[1]
    call = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", host]
    r = subprocess.run(call, cwd=root, check=True, capture_output=True)
    m = json.loads(r.stdout)
    by_id, nodes = {p["id"]: p for p in m["packages"]}, {n["id"]: n for n in m["resolve"]["nodes"]}
    todo, seen = [p["id"] for p in m["packages"] if p["name"] == "skald-cli"], set()
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        # Tests are not in the program. Build scripts may bring foreign sources along, so they stay in
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] != "dev" for k in d["dep_kinds"])]
    foreign = sorted((by_id[i] for i in seen if by_id[i]["source"]), key=lambda p: (p["name"], p["version"]))
    texts, rows = {}, []
    for p in foreign:
        name = f"{p['name']} {p['version']}"
        rows.append(f"{name}: {p['license'] or 'see its text'}, {p['repository'] or 'crates.io'}")
        home = Path(p["manifest_path"]).parent
        for f in sorted(home.rglob("*")):
            if TEXT.match(f.name) and f.suffix not in CODE and f.is_file() and len(f.relative_to(home).parts) < 5:
                text = f.read_text("utf8", errors="replace").replace("\r\n", "\n").strip()
                texts.setdefault(text, []).append(f"{name}, {f.relative_to(home).as_posix()}")
    out = "Skald contains these packages from crates.io. Their licence texts follow below.\n\n" + "\n".join(rows)
    for text, names in texts.items():
        out += f"\n\n{'=' * 100}\n" + "\n".join(names) + f"\n{'-' * 100}\n{text}"
    return out + "\n"


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf8")
    print(crates(Path(__file__).resolve().parent.parent))
