import sys

from bewegung import alles, bogen

if __name__ == "__main__":
    a = sys.argv[1:]
    fig = a[0]
    if len(a) > 1 and a[1] == "bild":
        n = 12
        r = a[2:]
        if "-n" in r:
            k = r.index("-n")
            n = int(r[k + 1])
            r = r[:k] + r[k + 2 :]
        bogen(fig, r, n)
    else:
        print("\n".join(alles(fig)) or "keine Auffälligkeiten")
