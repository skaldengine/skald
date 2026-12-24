"""Die Laborszene `stoffe_lager`: Mustertafeln für die Oberflächen ohne Download.
python art/labor/stoffe/lager.py schreibt nach games/labor/models/ (unversioniert), Boden und Halle: lack.py
Texturen, ebenso unversioniert, in der Bash:
for k in clinker sandstone tiles_metro roof_plain shakes adobe basalt silver_tarnished brocade flagstones pebbles \\
  forest_floor lawn terracotta tiles_pattern floorboards magma brick; do
  skald --game labor material new stoffe_$k --like $k; done
for k in concrete_stained clapboard wood_painted metal_worn enamel plaster_cracked rust_flaking; do
  skald --game labor material new stoffe_$k --like $k --wear 0.6; done"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from abrieb import balken, modell  # noqa: E402

if __name__ == "__main__":
    modell("stoffe_muster", [balken([0, 0.75, 0], [0.75, 0.75, 0.04])], "stoffe_muster")
    modell("stoffe_muster_boden", [balken([0, 0.05, 0], [0.75, 0.05, 0.75])], "stoffe_muster")
    modell("stoffe_muster_lang", [balken([0, 1.4, 0], [6.0, 1.4, 0.10])], "stoffe_muster")
