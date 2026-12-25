import sys

from trailer import bild, ton

if __name__ == "__main__":
    for a in sys.argv[1:] or ["ton", "bild"]:
        {"ton": ton, "bild": bild}[a]()
