"""Opens a page in Chrome without a window: python tests/web/watch.py FOLDER PICTURE …
Serves the folder under a path of its own, as GitHub Pages does, and saves what the canvas shows."""

import base64, functools, http.server, json, os, shutil, sys, tempfile, threading
from pathlib import Path

import look

OUT = Path("cache/web/chrome")
UNDER = "skald/play"
SIZE = (960, 540)
CANVAS = """
const done = arguments[arguments.length - 1];
const canvas = document.getElementById("canvas");
requestAnimationFrame(() => canvas.toBlob((blob) => {
  const reader = new FileReader();
  reader.onload = () => done(reader.result.split(",")[1]);
  reader.readAsDataURL(blob);
}, "image/png"));
"""


def main():
    pictures = sys.argv[2:]
    OUT.mkdir(parents=True, exist_ok=True)
    look.ALWAYS[2] = f"--window-size={SIZE[0]},{SIZE[1] + 160}"
    look.PIXEL = CANVAS
    with tempfile.TemporaryDirectory() as top:
        shutil.copytree(look.FOLDER, Path(top) / UNDER)
        serve = functools.partial(look.Quiet, directory=top)
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), serve)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        base = f"http://127.0.0.1:{server.server_port}/{UNDER}/"
        lines, bad = [], False
        for at in ["", *(f"?picture={n}" for n in pictures)]:
            for way in look.WAYS:
                got, png = look.visit(base + at, way)
                canvas, seen = got.pop("pixel"), got["seen"] or {}
                fine = seen.get("stage") == "done" and not seen.get("error")
                fine = fine and not [c for c in got["console"] if c.startswith("SEVERE")]
                print(json.dumps(got | {"page": at, "flags": way}, indent=1), flush=True)
                if fine:
                    look.WAYS = [way]
                    break
            name = at.partition("=")[2] or "moving"
            if fine:
                (OUT / f"{name}.png").write_bytes(base64.b64decode(canvas))
            (OUT / f"{name}_page.png").write_bytes(base64.b64decode(png))
            speed = f", {seen['per_second']:.1f} pictures per second" if "per_second" in seen else ""
            lines.append(f"- {name}: {'drawn' if fine else 'FAILED'}, {seen.get('note')}{speed}")
            bad |= not fine
    if out := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(out, "a", encoding="utf8") as f:
            f.write("\n".join(["### In Chrome", *lines, ""]))
    sys.exit(bad)


main()
