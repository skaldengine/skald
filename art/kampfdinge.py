import leise

import sys

import kampfdinge

if __name__ == "__main__":
    for n in sys.argv[1:] or ["glefe", "boden", "hoehle", "riss", "spalt", "runen", "feuerbogen"]:
        getattr(kampfdinge, n)()
