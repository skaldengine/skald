import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
ANIMS = os.path.join(HERE, "../../../tests/lab/anims")


def lies(p):
    with open(p, encoding="utf8") as f:
        return "\n".join(z for z in f.read().splitlines() if not z.startswith("#"))


people = lies(f"{ANIMS}/ai_people.toml")
clips = {m[1]: m[0].strip() for m in re.finditer(r"^\[(\w+)\]\n(?:(?!^\[\w+\]$).*\n?)*", people, re.M)}
off = ["# Made since art/lab/net/poses.py. Axes: x = right, y = upper, z = behind"]
off += [clips[k] for k in ("stand", "fight", "hits", "death")]
off.append(lies(f"{HERE}/throw.toml").strip())
with open(f"{ANIMS}/net_player.toml", "w", encoding="utf8", newline="\n") as f:
    f.write("\n".join(off) + "\n")
