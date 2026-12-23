"""Rewrites paths for a repository that holds one game: what was games/<name>/ and cache/art/ is its own folder now"""

import ast
import re

# Ordner in cache/art, die nur Zwischenstände halten und keine Quelle der Engine sind
BETWEEN = "parts|held|orun|glefe|mocap"
KINDS = "models|textures|sounds|motions"


def rules(game):
    """(Muster, Ersatz), der Reihe nach"""
    g = re.escape(game)
    return [
        # Die Szene von Winterwacht liegt in Weltenflug als Vorlage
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
        # Zwischenstände bleiben im cache, Quellen kommen in den Ordner des Spiels
        (r"cache/art/(?=(?:%s)\b)" % BETWEEN, "cache/"),
        (r"\"cache\", \"art\", (?=\"(?:%s)\")" % BETWEEN, '"cache", '),
        (r"cache/art/(?=blade_engraving)", "cache/"),
        (r"cache/art/", ""),
        (r"/cache/art(?=[\"'])", ""),
        (r", \"cache\", \"art\"", ""),
        (r"nach cache/art\b", "in den Ordner des Spiels"),
        (r"aus cache/art\b", "aus models/ und textures/"),
        (r"\bcache/art\b", "the folder of the game"),
        # Die Skripte aus scripts/demos liegen jetzt bei den anderen
        (r"scripts/demos/fetch_scans\.py", "art/scans_holen.py"),
        (r"scripts/demos/klamm\.py", "art/scans_einbauen.py"),
        (r"scripts/demos/arena_layout\.py", "art/arena_layout.py"),
        (r"art/labor/animation/(?=(?:held|riese|gang)\.toml|touche)", "art/aufnahmen/"),
        (r"games/labor/(?=motions)", ""),
        (r"LICENCES\.md", "lizenzen/Bewegung.md"),
        (r"parents\[2\]", "parents[1]"),
        # Was dabei an leeren Resten entsteht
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
    """Zeilen, die noch auf das alte Repository zeigen"""
    return [f"{name}:{n}: {z.strip()[:110]}" for n, z in enumerate(text.splitlines(), 1) if LEFT.search(z)]


def broken(name, text):
    """Ob ein Generator nach dem Umschreiben noch Python ist"""
    try:
        ast.parse(text)
    except SyntaxError as e:
        return [f"{name}:{e.lineno}: {e.msg}"]
    return []
