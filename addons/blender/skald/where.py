import os
import re
import shutil
import unicodedata
from pathlib import Path

HERE = Path(__file__).resolve().parent


def game(chosen, blend):
    if chosen:
        all_ = [Path(chosen)]
    else:
        all_ = Path(blend).parents if blend else []
    return next((p for p in all_ if (p / "game.toml").is_file()), None)


def program(chosen):
    note = HERE / "program.txt"
    wrote = note.read_text("utf8").strip() if note.is_file() else ""
    for p in (chosen, wrote):
        if p and os.path.isfile(p):
            return p
    return shutil.which("skald")


def file_name(name):
    return re.sub(r'[<>:"/\\|?*\x00-\x1f]+', "_", name).strip(" .") or "model"


def scene_name(name):
    plain = unicodedata.normalize("NFKD", name.replace("ß", "ss")).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "_", plain.lower()).strip("_") or "scene"


def words(text):
    return [a or b for a, b in re.findall(r'"([^"]*)"|(\S+)', text)]


def result(good, output):
    lines = [s.strip() for s in output.splitlines() if s.strip()]
    notes = [s.removeprefix("Note:").strip() for s in lines if s.startswith("Note:")]
    if good:
        return notes
    last = lines[-1] if lines else "Skald ended without a word"
    return [last.removeprefix("Error:").strip(), *notes]
