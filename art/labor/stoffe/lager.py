import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from abrieb import balken, modell  # noqa: E402

if __name__ == "__main__":
    modell("stoffe_muster", [balken([0, 0.75, 0], [0.75, 0.75, 0.04])], "stoffe_muster")
    modell("stoffe_muster_boden", [balken([0, 0.05, 0], [0.75, 0.05, 0.75])], "stoffe_muster")
    modell("stoffe_muster_lang", [balken([0, 1.4, 0], [6.0, 1.4, 0.10])], "stoffe_muster")
