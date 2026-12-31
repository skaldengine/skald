from shader_host import STEPS, numbers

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
AROUND = {
    "a tree beside the sky": 1,
    "the sky beside a tree": 2,
    "a tree with sky beside it": 1,
    "a neighbour without a place": 1,
    "the edge of a shadow": 2,
}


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
        most = 0.8 if name in EDGES[:3] else 0.95
        print(f"{name:29} {plain:.4f} off with one ray, {drawn:.4f} drawn along the edge")
        wrong += [f"{name}: {drawn:.4f} of {plain:.4f} is left along the edge"] * (drawn > plain * most)
    return wrong


def around():
    wrong = []
    for (name, goal), row in zip(AROUND.items(), numbers("around", len(AROUND))):
        ways, light = sorted({r[0] for r in row}), [r[1] for r in row]
        print(f"{name:29} follows image {ways}, light {min(light):.1f} to {max(light):.1f}")
        if ways != [goal]:
            wrong.append(f"{name}: a pixel beside an edge follows the wrong image")
        if any((x > 0.5) == (name == "the edge of a shadow") for x in light):
            wrong.append(f"{name}: the light around it is not seen")
    return wrong


def mirrors():
    return mirror() + ride() + edge() + around()
