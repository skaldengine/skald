"""What works without Blender: where the game and the program are, names and options. Tested by test_where.py"""

import os
import re
import shutil
import unicodedata
from pathlib import Path

HERE = Path(__file__).resolve().parent


def game(chosen, blend):
    """The folder with game.toml: the chosen one, else the nearest above the .blend file. None if there is none"""
    if chosen:
        all_ = [Path(chosen)]
    else:
        all_ = Path(blend).parents if blend else []
    return next((p for p in all_ if (p / "game.toml").is_file()), None)


def program(chosen):
    """The program skald: the one from the preferences, the one that wrote this add-on, or the one on the PATH"""
    note = HERE / "program.txt"
    wrote = note.read_text("utf8").strip() if note.is_file() else ""
    for p in (chosen, wrote):
        if p and os.path.isfile(p):
            return p
    return shutil.which("skald")


def file_name(name):
    """A name that every system can store. Skald makes the name in the game out of it"""
    return re.sub(r'[<>:"/\\|?*\x00-\x1f]+', "_", name).strip(" .") or "model"


def scene_name(name):
    """a–z, digits and _, as Skald wants it for a scene"""
    plain = unicodedata.normalize("NFKD", name.replace("ß", "ss")).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "_", plain.lower()).strip("_") or "scene"


def words(text):
    """Options one by one. In quotes they may contain spaces, and a backslash is only a backslash"""
    return [a or b for a, b in re.findall(r'"([^"]*)"|(\S+)', text)]


def result(good, output):
    """What the panel shows of the output of the import"""
    lines = [s.strip() for s in output.splitlines() if s.strip()]
    notes = [s.removeprefix("Note:").strip() for s in lines if s.startswith("Note:")]
    if good:
        return notes
    last = lines[-1] if lines else "Skald ended without a word"
    return [last.removeprefix("Error:").strip(), *notes]
