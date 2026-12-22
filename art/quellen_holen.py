"""Lädt die offenen Scans für die Höhle nach cache/quellen/<name>/.  python art/quellen_holen.py [name …]
Smithsonian Open Access (CC0): das unkomprimierte 150k-Modell. Poly Haven (CC0): glTF mit 2k-Texturen."""

import sys, json, os, urllib.request, urllib.parse

H = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "cache", "quellen")
SI = dict(
    buddha="d8c62be8-4ebc-11ea-b77f-2e728ce88125",
    versammlung="476ad7f6-6add-448d-af7f-9f2ca9ba9cb6",
    paradies="727b4bb6-ce87-40de-b07d-d492c1404221",
    fluegelwesen="0dc68216-3651-44c7-99cf-18e5d4d1eb9f",
    dreihorn="d8c623be-4ebc-11ea-b77f-2e728ce88125",
    krokodil="f7c0b3a8-384a-4972-8416-8feef636f789",
    raeucher="ce850625-2cf1-4c6f-9086-0d5845d9a664",
    wirbel="0de657e9-8be0-49a0-8239-c0ac872ae20f",
    wirbel2="c336a44b-01f3-4e23-bef9-1033fc1bbb4f",
    rippe="58667721-4bf5-493c-8197-c2242aee483f",
    horn="89d53d9e-13bd-4091-bcc0-966e676e40f5",
    wal="6bd320bc-25b0-4ef8-9654-a6bdeea28636",
    robbe="e45041be-c65c-4430-b882-0a86aff69c26",
    stachel="68adcbc1-84bc-4e3c-9f85-a08c81a5a820",
)
PH = dict(lion_head="2k", brass_diya_lantern="1k", root_cluster_02="2k", single_root="2k", pine_roots="2k")


def hole(u):
    return urllib.request.urlopen(
        urllib.request.Request(u, headers={"User-Agent": "asset-fetch/1.0"}), timeout=300
    ).read()


def lade(u, z):
    if not os.path.exists(z):
        os.makedirs(os.path.dirname(z), exist_ok=True)
        d = hole(u)
        open(z, "wb").write(d)
        print(os.path.relpath(z, H), len(d) >> 10, "KB", flush=True)


def si(n):
    d = {}
    for t in ("glb", "jpg"):
        for s in range(0, 1):
            d.update(
                {
                    (
                        r["content"]["file_type"],
                        r["content"].get("usage"),
                        r["content"].get("quality"),
                        r["content"]["uri"],
                    ): r["title"]
                    for r in json.loads(
                        hole(
                            "https://3d-api.si.edu/api/v1.0/content/file/search?"
                            + urllib.parse.urlencode(dict(model_url="3d_package:" + SI[n], file_type=t, rows=60))
                        )
                    )["rows"]
                }
            )
    d = {k: v for k, v in d.items() if SI[n] in k[3]}
    g = [k for k in d if k[0] == "glb" and k[1] == "Download3D" and "draco" not in k[3]]
    b = [k for k in d if k[0] == "jpg" and k[2] in ("Medium", "High")]
    if not g:
        print(n, "kein offenes Modell", [k[1:3] for k in d])
    for k in g[:1]:
        lade(k[3], f"{H}/{n}/{n}.glb")
    for k in b[:1]:
        lade(k[3], f"{H}/{n}/bild.jpg")


def ph(n):
    g = json.loads(hole(f"https://api.polyhaven.com/files/{n}"))["gltf"][PH[n]]["gltf"]
    lade(g["url"], f"{H}/{n}/{n}.gltf")
    for p, e in g["include"].items():
        lade(e["url"], f"{H}/{n}/{p}")


for n in sys.argv[1:] or list(SI) + list(PH):
    try:
        (si if n in SI else ph)(n)
    except Exception as e:
        print(n, "FEHLER", e)
