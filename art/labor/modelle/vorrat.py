"""Die Laborszene `modelle`: alles, was dort steht, kommt aus `skald model new`.
python art/labor/modelle/vorrat.py [skald] schreibt nach games/labor: models/ und textures/ (unversioniert) und
prefabs/vorrat_*.toml. Die Materialien stehen schon in materials/modelle.toml, der Befehl malt nur ihre Bilder.
Zuerst braucht es den Platz: python art/labor/stoffe/lack.py"""

import subprocess
import sys
from pathlib import Path

HIER = Path(__file__).resolve().parents[3]
# Name, Art, weitere Angaben
DINGE = """
hut           hut           --seed 3 --wear 0.55
door          door          --wear 0.5
well          well          --wear 0.5
cart          cart          --seed 2 --wear 0.6
fence         fence         --wear 0.5
fence_b       fence         --wear 0.8 --seed 7
gate          gate          --wear 0.5
barrel        barrel        --wear 0.3
barrel_old    barrel        --wear 0.95 --seed 4
crate         crate         --loose --wear 0.3
crate_flat    crate         --loose --wear 0.7 --seed 5 --size 1.1,0.6,0.7
chest         chest         --wear 0.5
sack          sack          --seed 2
pail          pail
bench         bench
table         table         --size 1.5,0.76,0.8
stool         stool
lamp_post     lamp_post     --wear 0.5
campfire      campfire
woodpile      woodpile      --seed 2
haystack      haystack      --size 2.4,2.3,2.4
stall         stall
tent          tent
signpost      signpost      --wear 0.6
tree          tree          --seed 2
tree_tall     tree          --seed 6 --size 8,11,8
conifer       conifer       --seed 3
conifer_small conifer       --seed 8 --size 2.6,5.0,2.6
dead_tree     dead_tree     --seed 4
bush          bush          --seed 2
reeds         reeds
stump         stump
log           log           --seed 3
rock          rock          --seed 4 --wear 0.8
rocks         rocks         --seed 2 --wear 0.6
cliff         cliff         --seed 5 --wear 0.6 --size 14,6,5
tower         tower         --wear 0.6
arch          arch          --wear 0.6
bridge        stone_bridge  --size 2.6,2.6,7.5
wall_new      wall          --wear 0
wall          wall          --wear 0.5
wall_old      wall          --wear 1 --seed 3
column        column        --wear 0.1
column_old    column        --wear 1 --seed 2
steps         steps         --wear 0.5 --size 2.2,1.75,2.6
ruin          ruin          --wear 0.8
container     container     --wear 0.6
drum          drum          --wear 0.2
drum_old      drum          --wear 1 --seed 3
pallet        pallet
pipe          pipe
pipe_bend     pipe_bend     --size 1.2,1.6,0.4
railing       railing
girder        girder        --wear 0.8
barrier       barrier       --wear 0.7
bollard       bollard
street_lamp   street_lamp
dumpster      dumpster      --wear 0.7
chair         chair
table_round   table_round
bed           bed
shelf         shelf
cupboard      cupboard
door_panel    door_panel
window        window
lantern       lantern
pedestal      pedestal
trough        trough
cairn         cairn
balustrade    balustrade
picket_fence  picket_fence
palisade      palisade
scaffold      scaffold
ladder        ladder
spiral_stairs spiral_stairs
stairs        stairs
wood_bridge   bridge
jetty         jetty
banner        banner
"""


def main():
    skald = sys.argv[1] if len(sys.argv) > 1 else str(HIER / "target" / "release" / "skald")
    for zeile in DINGE.strip().splitlines():
        name, art, *mehr = zeile.split()
        befehl = [skald, "--game", "labor", "model", "new", f"vorrat_{name}", "--like", art, "--group", "vorrat"]
        subprocess.run(befehl + mehr, cwd=HIER, check=True)
    boden = ["material", "new", "modelle_boden", "--like", "gravel", "--seed", "3"]
    subprocess.run([skald, "--game", "labor", *boden], cwd=HIER, check=True)


if __name__ == "__main__":
    main()
