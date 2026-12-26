import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from abrasion import beam, model  # noqa: E402

if __name__ == "__main__":
    model("surfaces_pattern", [beam([0, 0.75, 0], [0.75, 0.75, 0.04])], "surfaces_pattern")
    model("surfaces_pattern_ground", [beam([0, 0.05, 0], [0.75, 0.05, 0.75])], "surfaces_pattern")
    model("surfaces_pattern_long", [beam([0, 1.4, 0], [6.0, 1.4, 0.10])], "surfaces_pattern")
