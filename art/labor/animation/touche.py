"""Die Schwertaufnahmen von "Touché" (CSV, Unreal-Achsen, cm) als BVH, damit `skald import` sie lesen kann.
python -I art/labor/animation/touche.py <Ordner mit den CSV> <Zielordner>
Das erste Bild jeder Datei ist gestellt: aufrecht, Arme seitlich, Klinge nach vorne. Danach kommen die Aufnahmen,
alle Teile einer Nummer hintereinander. Quelle und Lizenz: LICENCES.md."""
import glob, os, sys
import numpy as np

EIN, AUS = sys.argv[1:3]
JOINTS = [("COG", None), ("spine_00", 0), ("spine_01", 1), ("spine_02", 2), ("spine_03", 3), ("sternum", 4),
          ("neck", 5), ("head", 6)]
for s in "lr":
    n = len(JOINTS)
    JOINTS += [(s + "_shoulder", 5), (s + "_arm", n), (s + "_elbow", n + 1), (s + "_wrist", n + 2),
               (s + "_leg", 0), (s + "_knee", n + 4), (s + "_ankle", n + 5), (s + "_ball", n + 6)]
NAMES = [j[0] for j in JOINTS]
UP = [j[1] for j in JOINTS]


def matrix(q):
    """Drehmatrizen aus (w, x, y, z)"""
    q = q / np.linalg.norm(q, axis=-1, keepdims=True)
    w, x, y, z = np.moveaxis(q, -1, 0)
    return np.stack([1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y),
                     2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x),
                     2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)], -1).reshape(*w.shape, 3, 3)


def turn(axis, deg):
    q = np.zeros(4)
    q[0], q[1 + axis] = np.cos(np.radians(deg / 2)), np.sin(np.radians(deg / 2))
    return matrix(q)


def euler(m):
    """Winkel z, x, y mit M = Z·X·Y, in Grad"""
    x = np.arcsin(np.clip(m[..., 2, 1], -1, 1))
    z = np.arctan2(-m[..., 0, 1], m[..., 1, 1])
    y = np.arctan2(-m[..., 2, 0], m[..., 2, 2])
    return np.degrees(np.stack([z, x, y], -1))


def read(files):
    parts = []
    for f in files:
        with open(f) as h:
            head = next(h).strip().split(",")
        wanted = [head.index(f"{n}:local:position:x" if n != ":" else n) for n in ["root"] + NAMES]
        cols = [c + k for c in wanted for k in range(7)]
        parts.append(np.loadtxt(f, delimiter=",", skiprows=1, usecols=cols, ndmin=2).reshape(-1, len(wanted), 7))
    v = np.concatenate(parts)
    # Unreal zählt linkshändig: x umdrehen, damit links links bleibt
    return v[..., :3] * [-1, 1, 1], matrix(v[..., 3:] * [1, 1, -1, -1])


def stand(rod):
    """Drehung jedes Knochens in der gestellten Haltung: oben y, vorne z, links x"""
    trunk = turn(2, 180)
    arm = {"l": turn(2, 90), "r": np.array([[0, -1, 0], [-1, 0, 0], [0, 0, -1.0]]).T}
    leg = {"l": np.eye(3), "r": turn(0, 180)}
    foot = {"l": (turn(0, -70), turn(0, -90)), "r": (turn(0, 110), turn(0, 90))}
    out = []
    for n in NAMES:
        s, part = n[0], n[2:]
        if n[1] != "_":
            out.append(trunk)
        elif part in ("shoulder", "arm", "elbow"):
            out.append(arm[s])
        elif part == "wrist":
            # Hand gestreckt, der Griff zeigt nach vorne
            bone = np.array([0, -1.0 if s == "l" else 1.0, 0])
            grip = rod[s] - bone * (rod[s] @ bone)
            grip /= np.linalg.norm(grip)
            own = np.stack([bone, grip, np.cross(bone, grip)], 1)
            to = np.array([1.0 if s == "l" else -1.0, 0, 0]), np.array([0, 0, 1.0])
            out.append(np.stack([to[0], to[1], np.cross(*to)], 1) @ own.T)
        elif part in ("leg", "knee"):
            out.append(leg[s])
        else:
            out.append(foot[s][part == "ball"])
    return np.array(out)


def write(path, pos, rot, offset, rate):
    out = ["HIERARCHY"]

    def joint(i, d):
        t = "\t" * d
        out.append(f"{t}{'ROOT' if i == 0 else 'JOINT'} {NAMES[i]}\n{t}{{")
        out.append(t + "\tOFFSET %.5f %.5f %.5f" % tuple(offset[i] if i else (0, 0, 0)))
        out.append(t + "\tCHANNELS " + ("6 Xposition Yposition Zposition " if i == 0 else "3 ")
                   + "Zrotation Xrotation Yrotation")
        kids = [k for k in range(len(UP)) if UP[k] == i]
        order.append(i)
        for k in kids:
            joint(k, d + 1)
        if not kids:
            out.append(f"{t}\tEnd Site\n{t}\t{{\n{t}\t\tOFFSET 0 {-6 if NAMES[i][0] != 'r' else 6} 0\n{t}\t}}")
        out.append(t + "}")

    order = []
    joint(0, 0)
    a = euler(rot)[:, order].reshape(len(pos), -1)
    out += ["MOTION", f"Frames: {len(pos)}", f"Frame Time: {1 / rate:.6f}"]
    out += [" ".join(f"{x:.4f}" for x in row) for row in np.concatenate([pos, a], 1)]
    with open(path, "w", newline="\n") as f:
        f.write("\n".join(out) + "\n")


def main():
    os.makedirs(AUS, exist_ok=True)
    groups = {}
    for f in sorted(glob.glob(os.path.join(EIN, "*.CSV"))):
        groups.setdefault(os.path.basename(f)[len("mf_crz_swd_static_"):].split(".")[0], []).append(f)
    for name, files in groups.items():
        p, r = read(files)
        # root und COG zusammenfassen, dann von z oben auf y oben
        root = p[:, 0] + np.einsum("nij,nj->ni", r[:, 0], p[:, 1])
        local = r[:, 1:].copy()
        local[:, 0] = r[:, 0] @ r[:, 1]
        lift = turn(0, -90)
        root, local[:, 0] = root @ lift.T, lift @ local[:, 0]
        offset = np.median(p[:, 1:], 0)
        world = local.copy()
        at = np.repeat(root[:, None], len(NAMES), 1)
        for i in range(1, len(NAMES)):
            world[:, i] = world[:, UP[i]] @ local[:, i]
            at[:, i] = at[:, UP[i]] + np.einsum("nij,j->ni", world[:, UP[i]], offset[i])
        # Beide Hände am Griff: die Linie zwischen ihnen ist die Klinge
        l, rr = NAMES.index("l_wrist"), NAMES.index("r_wrist")
        d = at[:, rr] - at[:, l]
        good = np.linalg.norm(d, axis=1) > 8
        rod = {s: np.median(np.einsum("nji,nj->ni", world[good][:, k], d[good]), 0) for s, k in (("l", l), ("r", rr))}
        w = stand({s: v / np.linalg.norm(v) for s, v in rod.items()})
        first = np.array([w[i] if UP[i] is None else w[UP[i]].T @ w[i] for i in range(len(w))])
        leg = sum(np.linalg.norm(offset[NAMES.index(n)]) for n in ("l_knee", "l_ankle"))
        pos = np.concatenate([[[0, leg + 6.0, 0]], root])
        write(os.path.join(AUS, f"sword_{name}.bvh"), pos, np.concatenate([first[None], local]), offset, 30.0)
        spread = np.median(np.linalg.norm(d, axis=1))
        print(f"sword_{name}.bvh: {len(root)} frames, hands {spread:.0f} cm apart, grip r {rod['r'].round(1)} l "
              f"{rod['l'].round(1)}, head {np.median(at[:, 7, 1]):.0f} cm")


main()
