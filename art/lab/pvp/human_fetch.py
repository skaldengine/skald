import io
import os
import sys
import urllib.request
import zipfile

TARGET = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../cache/pvp_sources/mh"))
RAW = "https://raw.githubusercontent.com/makehumancommunity/makehuman/master/makehuman/data/"
SINGLE = """3dobjs/base.obj rigs/default.mhskel rigs/default_weights.mhw
targets/macrodetails/caucasian-male-young.target
targets/macrodetails/universal-male-young-maxmuscle-averageweight.target
targets/macrodetails/universal-male-young-averagemuscle-averageweight.target""".split()
ARCHIVE = "http://files.makehumancommunity.org/asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip"
PARTS = ("clothes/male_worksuit01", "clothes/male_casualsuit06", "clothes/shoes0", "clothes/male_casualsuit04")


def question(u, since=None, till=None):
    k = {"User-Agent": "asset-fetch/1.0"}
    if since is not None:
        k["Range"] = f"bytes={since}-{till}"
    return urllib.request.urlopen(urllib.request.Request(u, headers=k), timeout=300)


class Fern(io.RawIOBase):
    def __init__(self, u):
        self.u, self.at, self.piece = u, 0, {}
        self.n = int(question(u, 0, 0).headers["Content-Range"].split("/")[1])

    def seekable(self):
        return True

    def readable(self):
        return True

    def tell(self):
        return self.at

    def seek(self, o, w=0):
        self.at = [0, self.at, self.n][w] + o
        return self.at

    def readinto(self, b):
        g = 1 << 18
        k = self.at // g
        if self.at >= self.n:
            return 0
        if k not in self.piece:
            self.piece[k] = question(self.u, k * g, min((k + 1) * g, self.n) - 1).read()
        d = self.piece[k][self.at - k * g :][: len(b)]
        b[: len(d)] = d
        self.at += len(d)
        return len(d)


def emit(name, d):
    p = os.path.abspath(os.path.join(TARGET, name))
    if not p.startswith(TARGET + os.sep):
        raise SystemExit(f"{name}: leaves its folder")
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "wb") as f:
        f.write(d)
    print(name, len(d) >> 10, "KB", flush=True)


if __name__ == "__main__":
    z = zipfile.ZipFile(io.BufferedReader(Fern(ARCHIVE), 1 << 16))
    if sys.argv[1:] == ["listing"]:
        for i in z.infolist():
            print(i.filename, i.file_size)
        raise SystemExit
    for n in SINGLE:
        emit(os.path.basename(n), question(RAW + n).read())
    for i in z.infolist():
        if not i.is_dir() and any(t in i.filename for t in PARTS):
            emit(i.filename, z.read(i))
