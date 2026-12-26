import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from store import lend  # noqa: E402

MODELS = """house1 lantern fence0 fence1 barrel crate cart well campfire woodpile birch0 birch1 birch2 mill
seatlog handlantern""".split()

if __name__ == "__main__":
    lend({m: m for m in MODELS}, "scenery_")
