import json, re, shutil, subprocess, sys
from pathlib import Path

skald, out = str(Path(sys.argv[1]).resolve()), Path(sys.argv[2]).resolve()
OLD = re.compile(r'^\s*\[\[(entity|light|prefab|vehicle)\]\]|^parts\.|\bparts\s*=|parts\.of|\.parts\b|^mass\s*=|"skald/parts"|^\s*rows', re.M)
GUIDES = ["first-place", "first-3d-game", "first-character", "first-story-game", "first-online-game", "getting-started"]
GAME = 'engine = "0.3.0"\ntitle = "t"\nstart = "start"\n'
done = []

def stubs(files):
    out, text = {}, "\n".join(files.values())
    names = re.findall(r'prefab = "([\w/]+)"', text)
    for m in re.findall(r"^things = \{(.*?)\}", text, re.M):
        names += re.findall(r'"([\w/]+)"', m)
    for n in names:
        own = n.split("/")[-1]
        more = "[[entity]]\nname = \"lamp\"\nlight = { power = 1 }\n[[entity]]\nname = \"tent\"\nmodel = \"tent\"\n[[entity]]\nname = \"fire\"\nlight = { power = 1 }\n" if own == "camp" else ""
        out[f"prefabs/{n}.toml"] = f'[[entity]]\nname = "{own}"\nmodel = "{own}"\n' + more
    return out

def upgrade(files):
    files = {**stubs(files), **files}
    at = out / "work"
    shutil.rmtree(at, ignore_errors=True)
    for name, text in {"game.toml": GAME, **files}.items():
        (at / name).parent.mkdir(parents=True, exist_ok=True)
        (at / name).write_text(text, "utf8", newline="\n")
    r = subprocess.run([skald, "upgrade", "--objects"], cwd=at, capture_output=True, timeout=120)
    said = (r.stdout + r.stderr).decode("utf8", "replace")
    now = {str(p.relative_to(at)).replace("\\", "/"): p.read_text("utf8") for p in at.rglob("*")
           if p.is_file() and "cache" not in p.relative_to(at).parts and ".upgrade" not in p.relative_to(at).parts}
    return r.returncode, said, now

for page in sorted(Path("docs/en").glob("*.md")):
    files, seen = {}, 0
    for m in re.finditer(r"^```(toml|lua)\n(.*?)^```", page.read_text("utf8"), re.S | re.M):
        kind, text = m[1], m[2]
        seen += 1
        head = re.match(r"(?:#|--) ((?:scenes|scripts|prefabs|bots)/[\w./-]+\.(?:toml|luau))\s*\n", text)
        guide = page.stem in GUIDES and head
        if guide:
            files[head[1]] = text
        if not OLD.search(text):
            continue
        name = head[1] if head else ("scenes/start.toml" if kind == "toml" else "scripts/start.luau")
        wrap = kind == "toml" and not re.search(r"^\[", text, re.M)
        given = "[[entity]]\n" + text if wrap else text
        code, said, now = upgrade({**(files if guide else {}), name: given})
        new = now.get(name) or now.get(name.replace("scripts/parts", "scripts/components"))
        done.append({"page": page.name, "nr": seen, "kind": kind, "wrap": wrap, "file": name, "old": text, "new": new, "code": code, "said": said[-3000:]})
(out / "blocks.json").write_text(json.dumps(done, indent=1, ensure_ascii=False), "utf8")
shutil.rmtree(out / "work", ignore_errors=True)
for kind in ["thirdperson", "topdown2d"]:
    subprocess.run([skald, "new", kind, "--kind", kind], cwd=out, check=True)
    shutil.copytree(out / kind, out / (kind + "_before"), ignore=shutil.ignore_patterns("cache"))
    r = subprocess.run([skald, "upgrade", "--objects"], cwd=out / kind, capture_output=True)
    (out / (kind + ".txt")).write_bytes(r.stdout + r.stderr)
for p in list(out.rglob("*")):
    if p.is_file() and p.suffix not in (".toml", ".luau", ".json", ".txt", ".md"):
        p.unlink()
