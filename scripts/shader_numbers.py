"""Runs functions of the shaders on the processor and checks their numbers: python scripts/shader_numbers.py
Needs slangc and a C++ compiler, no graphics card. What is computed stands in scripts/numbers/."""

import argparse, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OPTIONS = "-entry numbers -stage compute -target cpp -warnings-disable 39001,41012,39029,30856,41017".split()
STEPS = 101
COVERS = [f"{cover} in {place} surroundings" for cover in ("dirt", "film", "steel") for place in ("dark", "bright")]
ROWS = ("houses without a gap", "a gap between two houses", "the end of the row", "houses behind the river")
MOST = {
    "a slim tree from the side": 0.55,
    "a round tree from the side": 0.7,
    "a slim tree from above": 0.65,
    "a round tree from above": 0.9,
}
LEAVES = (
    "a green leaf before the sun",
    "an autumn leaf before the sun",
    "needles before the sun",
    "a green leaf before a lamp",
    "a leaf with the sun on it",
)
SUNS = (
    "the sun of [sky]",
    "the painted sun",
    "the sun behind a cloud",
    "painted haze, clouds = 0.2",
    "painted cover, clouds = 0.8",
    "haze, fog = 0 to 0.003",
    "around a low sun, haze = 1.8",
    "around the sun, haze = 1.8",
    "around the sun, haze = 1",
    "the edge, haze = 0.5 to 3",
)
CRACKS = ("tar over a crack", "tar where the noise is flat", "tar over a crack far away")
MIRRORS = ("a mirror image at rest", "a mirror image at walking pace", "a mirror image at 60 km/h")
EDGES = [f"{what}, {turn}" for what in ("edge", "thin line") for turn in ("nearly level", "slanted", "steep")]
RIDES = (
    "the horizon in the paint",
    "a rail beside the car",
    "trees in the paint",
    "a car that drives behind",
    "trees while the car turns",
    "a car that passes the camera",
)
TURF = (
    "a thick meadow",
    "litter that lies flat",
    "a few blades",
    "a meadow with paints = 0.5",
    "a meadow with paints = 0",
)
HOST = (ROOT / "scripts/numbers/host.cpp").read_text("utf8")


def tool(own, names, why):
    found = [os.environ.get(own), *(shutil.which(n) for n in names)]
    if path := next((str(p) for p in found if p and Path(p).is_file()), None):
        return path
    sys.exit(why)


def slangc():
    folder = ROOT / "tools/slang/bin"
    why = "slangc is missing. Set it up once with scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux)"
    return tool("SKALD_SLANGC", [str(folder / "slangc.exe"), str(folder / "slangc"), "slangc"], why)


def build(source, program):
    if os.name != "nt":
        cxx = tool("CXX", ["c++", "g++", "clang++"], "A C++ compiler is missing. Install g++ or clang")
        return subprocess.run([cxx, "-std=c++17", "-O1", "-w", source, "-o", program], capture_output=True, text=True)
    where = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
    ask = [where, "-latest", "-products", "*", "-property", "installationPath"]
    home = subprocess.run(ask, capture_output=True, text=True).stdout.strip() if where.is_file() else ""
    if not home:
        sys.exit("A C++ compiler is missing. Install Visual Studio with C++")
    ready = Path(home) / "VC/Auxiliary/Build/vcvars64.bat"
    call = f'call "{ready}" >nul && cl /nologo /std:c++17 /EHsc /w "{source}" /Fe:"{program}"'
    return subprocess.run(f'cmd /s /c "{call}"', cwd=program.parent, capture_output=True, text=True)


def numbers(name, kinds):
    with tempfile.TemporaryDirectory() as folder:
        to = Path(folder)
        file, made = ROOT / f"scripts/numbers/{name}.slang", to / "numbers.cpp"
        call = [slangc(), file, *OPTIONS, "-I", ROOT / "shaders", "-o", made]
        run = subprocess.run(call, capture_output=True, text=True)
        if run.returncode:
            sys.exit(f"{file.name} does not compile:\n{run.stdout}{run.stderr}")
        field = re.search(r"On_0\* (on_\d+);", made.read_text("utf8"))[1]
        host = HOST.replace("SIZE", str(kinds * STEPS * 2)).replace("FIELD", field)
        host = host.replace("KINDS", str(kinds)).replace("STEPS", str(STEPS))
        (to / "main.cpp").write_text(host, "utf8")
        run = build(to / "main.cpp", to / "numbers.exe")
        if run.returncode:
            sys.exit(f"The C++ of {file.name} does not compile:\n{run.stdout[-3000:]}{run.stderr[-3000:]}")
        out = subprocess.run([to / "numbers.exe"], capture_output=True, text=True, check=True).stdout.split()
    flat = [float(x) for x in out]
    return [[flat[(k * STEPS + s) * 2 :][:2] for s in range(STEPS)] for k in range(kinds)]


def paint():
    wrong = []
    for name, row in zip(COVERS, numbers("paint", len(COVERS))):
        light, shown = [r[0] for r in row], [r[1] for r in row]
        low, high = min(light[0], light[-1]), max(light[0], light[-1])
        jump = max(abs(a - b) for a, b in zip(light, light[1:]))
        print(f"{name:29}", *(f"{p} %: {light[p]:.3f} ({shown[p]:.0%})" for p in (0, 25, 50, 51, 75, 99, 100)))
        if any(s < 0.999 for s in shown[:51]):
            wrong.append(f"{name} takes the paint away although it covers no more than half of it")
        if shown[-1] > 0:
            wrong.append(f"{name} that covers everything still shows paint")
        if jump > 0.05 * high:
            wrong.append(f"{name}: from one percent to the next the brightness jumps by {jump:.3f}")
        if "steel" in name:
            continue
        if max(light) > high * 1.1:
            wrong.append(f"{name}: in between it is brighter ({max(light):.3f}) than both ends ({high:.3f})")
        if min(light) < low * 0.9:
            wrong.append(f"{name}: in between it is darker ({min(light):.3f}) than both ends ({low:.3f})")
    return wrong


def water():
    wrong = []
    for name, row in zip(ROWS, numbers("water", len(ROWS))):
        hidden, behind = [r[0] for r in row], [r[1] for r in row]
        print(f"{name:29} hidden {sum(hidden):3.0f} times of {STEPS}, {sum(behind):3.0f} are right")
        if any(h > b for h, b in row):
            wrong.append(f"{name}: a river that can be seen counts as hidden")
        if sum(hidden) < 0.8 * sum(behind):
            wrong.append(f"{name}: a river that nobody can see is drawn")
    return wrong


def trees():
    wrong = []
    for name, row in zip(MOST, numbers("tree", len(MOST))):
        size, lost = [r[0] for r in row], [r[1] for r in row]
        print(f"{name:29}", *(f"{20 + 2 * k} px: {size[k]:.0%}" for k in (0, 26, 60, 90)))
        if min(lost) < 0:
            wrong.append(f"{name}: there is no tree in the picture, so the test says nothing")
        if max(lost) > 0:
            wrong.append(f"{name}: the picture cuts off up to {max(lost):.0f} lit points at its edge")
        most = MOST[name]
        if sum(size[26:]) / len(size[26:]) > most:
            wrong.append(f"{name}: the picture is larger than {most:.0%} of a square around the whole ball")
    return wrong


def leaves():
    wrong = []
    for name, row in zip(LEAVES, numbers("leaf", len(LEAVES))):
        light, hue = [r[0] for r in row], [r[1] for r in row]
        print(f"{name:29}", *(f"sss {s / 100}: {light[s]:.0%} ({hue[s]:.2f})" for s in (0, 10, 25, 40, 60, 80, 100)))
        front = name == LEAVES[-1]
        if not front and light[0] > 0:
            wrong.append(f"{name}: light shines through although sss is 0")
        if not front and any(b <= a for a, b in zip(light, light[1:])):
            wrong.append(f"{name}: a larger sss does not let more light through")
        if abs(light[60] - 1) > 0.08:
            wrong.append(f"{name}: with the usual sss of 0.6 it is {light[60]:.0%} as bright as it used to be")
        if front and max(abs(x - 1) for x in light) > 0.15:
            wrong.append(f"{name}: sss changes how bright it is from the front")
        shift = max(hue) if "autumn" not in name else 1 / min(hue)
        if shift > 1.02:
            wrong.append(f"{name}: the light through it has another colour than the leaf")
    return wrong


def turf():
    wrong, seen = [], {}
    for name, row in zip(TURF, numbers("turf", len(TURF))):
        covers, contrast = [r[0] for r in row], [r[1] for r in row]
        seen[name] = covers
        print(f"{name:29}", *(f"{m} m: {covers[m - 2]:.0%} ({contrast[m - 2]:.2f})" for m in (5, 10, 20, 30, 60, 100)))
        jump = max(abs(a - b) for a, b in zip(covers, covers[1:]))
        if jump > 0.08:
            wrong.append(f"{name}: within one metre it covers {jump:.0%} more, which draws a ring")
        if name != TURF[0] and min(contrast) < 1.5:
            wrong.append(f"{name}: of a contrast of 3 on the ground only {min(contrast):.2f} is left")
        if name == TURF[0] and contrast[58] > 1.15:
            wrong.append(f"the ground shows through a thick meadow at 60 m with a contrast of {contrast[58]:.2f}")
    meadow, litter, few, half, none = (seen[n] for n in TURF)
    if any(abs(h - m * 128 / 255) > 1e-3 or n > 0 for m, h, n in zip(meadow, half, none)):
        wrong.append("paints does not say how much of its colour the grass gives to the ground")
    if meadow[58] < 0.9:
        wrong.append(f"a thick meadow covers only {meadow[58]:.0%} of the ground at 60 m")
    if max(litter) > 0.75 or litter[18] > 0.6:
        wrong.append(f"litter covers {litter[18]:.0%} at 20 m and up to {max(litter):.0%}")
    if few[28] > 0.4:
        wrong.append(f"a few blades cover {few[28]:.0%} of the ground at 30 m")
    return wrong


def halo(name, row):
    glow, disc = [r[0] for r in row], [r[1] for r in row]
    if name == SUNS[9]:
        if any(abs(a - 1) > 1e-3 or b > 1e-3 for a, b in row[:21]):
            return [f"{name}: the disc has changed in clear air"]
        return [] if disc[52] > 0.1 and min(glow) > 0.1 else [f"{name}: haze leaves a hard edge or takes the sun away"]
    wrong = [] if max(disc) == disc[50] else [f"{name}: the disc is not where the sun is"]
    if name == SUNS[8]:
        return wrong + ([f"{name}: clear air has a halo"] if max(glow) > 0 else [])
    sides = glow[:51], glow[:49:-1]
    if any(b < a or a == b > 0 for side in sides for a, b in zip(side, side[1:])):
        wrong.append(f"{name}: the sky does not get brighter towards the sun")
    if glow[50] < 5 * glow[0] or glow[50] > 0.1 * 45:
        wrong.append(f"{name}: the halo is too wide or as bright as the sun")
    return wrong


def sun():
    wrong = []
    for name, row in zip(SUNS, numbers("sun", len(SUNS))):
        print(f"{name:29}", *(f"{s} %: {row[s][0]:.3g} ({row[s][1]:.2f})" for s in (0, 10, 35, 50, 75, 90, 100)))
        if name == SUNS[3] and (row[70][0] < 0.25 or row[70][1] < 0.02):
            wrong.append(f"{name}: haze that nobody sees takes the sun away, or leaves it a hard edge")
        if name == SUNS[4] and row[60][0] > 0.01:
            wrong.append(f"{name}: the sun shines through a thick cloud")
        if name == SUNS[5] and (abs(row[0][0] - 1) > 1e-3 or row[30][0] < 0.1 or row[30][1] < 0.3):
            wrong.append(f"{name}: haze leaves the sun a hard edge, takes it away, or changes it where there is none")
        if name in SUNS[6:]:
            wrong += halo(name, row)
        if name in SUNS[3:]:
            continue
        if name != SUNS[2]:
            if any(abs(now - then) > 1e-3 for now, then in row):
                wrong.append(f"{name}: sun_disc does not say how bright the disc is")
            continue
        if any(b[0] <= a[0] for a, b in zip(row, row[1:])):
            wrong.append(f"{name}: more light through the cloud does not make it brighter")
        if abs(row[-1][0] - 1) > 1e-3 or row[-1][1] > 1e-3:
            wrong.append(f"{name}: where no cloud is, the disc has changed")
        if row[75][0] < 0.1 or row[30][0] > 0.02:
            wrong.append(f"{name}: a thin cloud takes the disc away, or a thick one leaves it")
        if min(edge for _, edge in row[1:61]) < 0.4:
            wrong.append(f"{name}: the disc keeps a hard edge behind a cloud that takes away 40 %")
    return wrong


def road():
    wrong = []
    for name, row in zip(CRACKS, numbers("road", len(CRACKS))):
        wide, other = sorted(r[0] for r in row), [r[1] for r in row]
        print(f"{name:29}", *(f"{p} %: {wide[p] * 100:.1f} cm" for p in (0, 5, 50, 95, 100)))
        if name == CRACKS[2]:
            if abs(sum(wide) / sum(other) - 1) > 0.2:
                wrong.append(f"{name}: it darkens the road {sum(wide) / sum(other):.2f} times as much as close by")
            continue
        if min(other) < 0.99:
            wrong.append(f"{name}: the line has a gap where only {min(other):.0%} of it is left")
        if wide[0] < 0.05 or wide[95] > 0.1 or wide[-1] > 0.15:
            wrong.append(f"{name}: the line is {wide[0] * 100:.0f} to {wide[-1] * 100:.0f} cm wide")
    return wrong


def mirror():
    wrong = []
    for name, row in zip(MIRRORS, numbers("mirror", len(MIRRORS))):
        noisy, even = [r[0] for r in row], [r[1] for r in row]
        print(f"{name:29}", *(f"{p} %: {noisy[p]:.0%} ({even[p]:.0%})" for p in (0, 10, 18, 25, 35, 50, 100)))
        if name == MIRRORS[0]:
            if max(noisy + even) > 0:
                wrong.append(f"{name}: what was remembered is given up although nothing moves")
            continue
        if max(noisy[2:19]) > 0:
            wrong.append(f"{name}: the noise of single rays counts as another image")
        if min(noisy[50:] + even[5:]) < 0.99:
            wrong.append(f"{name}: an image that has gone is still remembered")
    return wrong


def ride():
    wrong, rows = [], numbers("ride", len(RIDES) * 2)
    for name, row, paint in zip(RIDES, rows, rows[len(RIDES) :]):
        off, along, found = *(sorted(r[1] for r in x) for x in (row, paint)), sum(r[0] for r in row) / STEPS
        print(f"{name:29} found {found:.0%}, {off[50]:.2f} to {off[-1]:.2f} px off, with the paint {along[50]:.1f}")
        lost = found < 0.98 or off[-1] > 0.35
        wrong += [f"{name}: its old place is found {found:.0%} of the time, up to {off[-1]:.2f} px off"] * lost
    return wrong


def edge():
    wrong = []
    for name, row in zip(EDGES, numbers("edge", len(EDGES))):
        plain, drawn = ((sum(r[i] ** 2 for r in row) / STEPS) ** 0.5 for i in (0, 1))
        print(f"{name:29} {plain:.3f} off with one ray, {drawn:.3f} with three and along the edge")
        wrong += [f"{name}: {drawn:.3f} of {plain:.3f} is left along the edge"] * (drawn > plain * 0.8)
    return wrong


if __name__ == "__main__":
    argparse.ArgumentParser(description=__doc__).parse_args()
    faults = paint() + water() + turf() + trees() + leaves() + sun() + road() + mirror() + ride() + edge()
    print("\n".join(faults) or "All numbers of the shaders are right")
    sys.exit(bool(faults))
