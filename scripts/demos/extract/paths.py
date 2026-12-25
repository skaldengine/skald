import ast
import re

BETWEEN = "parts|held|orun|glefe|mocap"
KINDS = "models|textures|sounds|motions"


def rules(game):
    g = re.escape(game)
    return [
        *([(r"/games/winterwacht\b", "/art/vorlage")] if game != "winterwacht" else []),
        (r"\.\./games/(?:%s)/" % g, "../"),
        (r"/games/(?:%s)/" % g, "/"),
        (r"/games/(?:%s)(?=[\"'])" % g, ""),
        (r"\bgames/(?:%s|kampf)/" % g, ""),
        (r"\bgames/(?:%s|kampf)\b" % g, "the folder of the game"),
        (r", \"games\", \"(?:%s|kampf)\"" % g, ""),
        (r" / \"games\" / \"%s\"" % g, ""),
        (r" / \"\.\.\" / \"games\"", ""),
        (r"\"\.\.\", \"\.\.\", \"games\", \"%s\"" % g, '".."'),
        (r"\"--game\", \"%s\", " % g, ""),
        (r"--game %s " % g, ""),
        (r"--game labor (?=import )", ""),
        (r"cache/art/(?=(?:%s)\b)" % BETWEEN, "cache/"),
        (r"\"cache\", \"art\", (?=\"(?:%s)\")" % BETWEEN, '"cache", '),
        (r"cache/art/(?=blade_engraving)", "cache/"),
        (r"cache/art/", ""),
        (r"/cache/art(?=[\"'])", ""),
        (r", \"cache\", \"art\"", ""),
        (r"nach cache/art\b", "in den Ordner des Spiels"),
        (r"aus cache/art\b", "aus models/ und textures/"),
        (r"\bcache/art\b", "the folder of the game"),
        (r"scripts/demos/fetch_scans\.py", "art/scans_holen.py"),
        (r"scripts/demos/klamm\.py", "art/scans_einbauen.py"),
        (r"scripts/demos/arena_layout\.py", "art/arena_layout.py"),
        (r"art/labor/animation/(?=(?:held|riese|gang)\.toml|touche)", "art/aufnahmen/"),
        (r"games/labor/(?=motions)", ""),
        (r"LICENCES\.md", "lizenzen/Bewegung.md"),
        (r"parents\[2\]", "parents[1]"),
        (r" \+ \"\"(?=[,)\s])", ""),
        (r"\bshared = true\n", ""),
    ]


def rewrite(text, game):
    for a, b in rules(game):
        text = re.sub(a, b, text)
    return text


LEFT = re.compile(
    r"games/|[\"']games[\"']|cache/art|[\"']cache[\"'], [\"']art[\"']|scripts/demos|"
    r"--game [a-z]|[\"']--game[\"'], [\"']"
)


def left(name, text):
    return [f"{name}:{n}: {z.strip()[:110]}" for n, z in enumerate(text.splitlines(), 1) if LEFT.search(z)]


def broken(name, text):
    try:
        ast.parse(text)
    except SyntaxError as e:
        return [f"{name}:{e.lineno}: {e.msg}"]
    return []
