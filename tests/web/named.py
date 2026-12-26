import gzip, os, re, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LINK = re.compile(r'<a href="\./(player-[0-9a-f]+)/licences\.txt"')
TREE = ["cargo", "tree", "--target", "wasm32-unknown-unknown", "-e", "normal,build", "--prefix", "none"]
OTHERS = ["musl as a whole", "Arseny Kapoulkine", "Roblox Corporation", "SADIE II", "The Inter Project Authors",
          "Apache License\n"]


def built_of():
    lines = subprocess.run(TREE, cwd=ROOT / "tests/web/draw", check=True, capture_output=True, text=True).stdout
    rows = (re.fullmatch(r"(\S+) v(\S+)((?: \([^)]*\))*)", line) for line in lines.splitlines() if line)
    return {f"{r[1]} {r[2]}" for r in rows if not re.search(r"[/\\]", r[3])}


def inside(program):
    found = re.findall(rb"index\.crates\.io-[0-9a-f]+/([a-zA-Z0-9_-]+?)-(\d+\.[^/]+)/", gzip.decompress(program))
    return {f"{name.decode()} {version.decode()}" for name, version in found}


def main():
    built = Path(sys.argv[1])
    player = built / LINK.search((built / "index.html").read_text("utf8"))[1]
    raw = (player / "licences.txt").read_bytes()
    text = raw.decode("utf-8-sig")
    rows = set(re.findall(r"^(\S+ \d\S*): ", text, re.M))
    texts = set(re.findall(r"^(\S+ \d\S*), ", text, re.M))
    tree, program = built_of(), inside((player / "program.bin").read_bytes())
    wrong = [f"not in the list: {n}" for n in sorted((tree | program) - rows)]
    wrong += [f"without a text: {n}" for n in sorted((tree | program) - texts)]
    wrong += [f"missing: {t.strip()}" for t in OTHERS if t not in text]
    if len(tree) < 100 or len(program) < 30:
        wrong.append("too few packages were found to compare with")
    said = f"{len(tree)} packages of cargo tree and {len(program)} named inside the program, {len(rows)} in the text"
    said = f"- Licences of the player: {'FAILED' if wrong else 'ok'}, {said}, {len(raw)} bytes"
    print("\n".join([said, *wrong]))
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join([said, *wrong, ""]))
    sys.exit(bool(wrong))


main()
