# Dateiformate

Unbekannte Felder sind Fehler und werden mit Zeile gemeldet. Alles hat Vorgaben, nur Abweichungen hinschreiben.

## game.toml

`title`, `start` (Szene), `fps` (60), `gpu_budget_ms` (0 = aus fps), `preload` (Modelle, die nur Skripte erzeugen), `height` (Höhenkarte des Geländes in cache/art, Vorgabe height.bin).

## scenes/*.toml

```toml
[env]                       # Wetter und Bildstimmung, alles auch im Skript als world.env.*
sun_angle = 210             # Himmelsrichtung in Grad
sun_height = 18
sun_color = [1, 0.86, 0.72]
sun_strength = 1.5
fog = 0.006
snowfall = 0.6
wind = 1.0
exposure = 1.6

[camera]                    # Startkamera, danach gehört sie dem Skript
pos = [0, 2, 6]
target = [0, 1, 0]
fov = 50

[[entity]]                  # braucht model, character, collider, light oder fire
name = "altar"              # für Skripte, darf fehlen
model = "altar"             # cache/art/models/altar.skraw
pos = [0, 0, -3.5]
rot = [180, 0, 0]           # Grad: um y, dann nicken, dann rollen
scale = 1.0                 # oder [x, y, z]
ground = true               # pos.y zählt ab dem Boden
snow = -1                   # Schneeauflage, -1 = wie Umgebung
glow = 0
tags = ["ziel"]
collider = { shape = "box", size = [0.5, 0.4, 0.5], offset = [0, 0.4, 0] }   # box: halbe Kanten, capsule/cylinder: Radius und halbe Höhe, sphere: Radius
mass = 0                    # über 0: beweglich, in kg
tint = [1, 1, 1, 0]         # Farbe und wie stark sie gilt
paint = { w_cloak = "mantel_rot" }   # andere Materialien nur für dieses Ding
light = { color = [1, 0.5, 0.2], power = 8, radius = 0.1, range = 12, flicker = 0.4 }
fire = { pos = [0, 1, 0], scale = 1, power = 12, tint = [1, 1, 1] }   # Flammen samt Licht, tint färbt sie um

[[entity]]
name = "held"
character = "wanderer"      # characters/wanderer.toml

[[scatter]]                 # viele Kopien, zufällig und doch immer gleich
models = ["kiefer0", "kiefer1"]
count = 300
seed = 4
center = [0, 0]
radius = [20, 74]           # Ring
scale = [0.8, 1.3]
spacing = 2.2               # Mindestabstand
clump = 0.4                 # 0 gleichmäßig, 1 in Gruppen
avoid = [[0, 0, 15]]        # x, z, Radius
path = [[0, 12], [3, 30]]   # frei bleibender Weg
paths = []                  # mehrere solche Wege
path_width = 2.5
height = [0, 60]            # nur in dieser Geländehöhe
max_slope = 48              # Grad
sink = 0.1
align = 0.3                 # 1 = am Hang ausgerichtet
tilt = 5                    # zufällige Neigung in Grad
snow = -1                   # wie bei Dingen
wind = true
collide = 0.3               # Radius der Kollision, 0 = keine
rt = true                   # in Spiegelungen und Schatten sichtbar

[[light]]
[fire]                      # Lagerfeuer als Volumen: pos, scale, power
```

Weitere Werte in `[env]`: `sun_size` (scheinbarer Durchmesser in Grad, größer = weichere Schatten), `moon`, `zenith`, `horizon` (Himmelsfarben), `sky` (Helligkeit des Himmels), `clouds`, `aurora`, `fog_height`, `saturation`, `contrast`, `lift` (Farbe der dunkelsten Töne), `vignette`, `snow_cover` (Schnee auf allem, was kein eigenes `snow` hat).

`script = "scripts/x.luau"` wählt eine andere Skriptdatei.

## materials.toml

```toml
[gold]
a = { set = "gold", size = 0.09, tint = [1,1,1], rough = 1, metal = 1, bump = 1, depth = 0, uv = false }
b = { set = "enamel", size = 0.06 }   # zweite Lage, wo die Maske im Modell es will
blend = 8          # Härte des Übergangs, folgt der Höhe der Textur
emissive = [0,0,0]
sss = 0            # Licht dringt ein: Haut, Schnee, Eis
sparkle = 0        # Eiskristalle
snow = 1           # wie gern Schnee liegen bleibt
two_sided = false
cloth = false
grain = false      # Holzmaserung läuft längs jedes Balkens, braucht art/maserung.py
wear = 0.6         # Dreck in Winkeln, Wasserläufe, blanke Kanten. Ohne Angabe wählt die Engine
folds = 0          # Knitterfalten, ohne Angabe 1 bei cloth
glow_mask = 0      # 1: leuchtet nur, wo die Maske der Textur es will, -1: nach Zufallswert der Ecken
special = ""       # terrain, runes, gem, ember
```

`size` ist die Kachelgröße in Metern. `rough`, `metal`, `tint` multiplizieren die Textur. `depth` ist echte sichtbare Tiefe in Metern, nur mit `uv = true` und im Gelände. `detail` (1) ist die Stärke der feinen Struktur aus der Nähe und der großen Flecken aus der Ferne.

Das Gelände hat drei Lagen: `a` Schnee, `b` Boden darunter, `c` Fels, der an steilen Hängen von selbst erscheint.

Ein Textursatz besteht aus `cache/art/textures/<set>_base.png` (Farbe), `_norm.png`, `_orm.png` (Verdeckung, Rauheit, Metall), `_height.png`, wahlweise `_mask.png`.

## characters/*.toml

`model`, `anims`, `idle` (Grundhaltung), `scale`, `radius`, `height`, `weight`, `accel`, `gap` (Abstand, den Ausfallschritte zum Gegner lassen), `print` (Fußabdruck: Länge, Breite, Tiefe), `hurt = [["hips","chest",0.2], …]` (treffbare Kapseln), `[weapon]` mit `model`, `offset`, `rot`, `scale`, `blade = [von, bis, radius]`.

Drachen, Schlangen und andere Wesen ohne Menschenskelett setzen `body = "spine"`: den Namen der Knochenkette vom Hals zum Schwanz (`spine_0`, `spine_1`, …). `hair = ["mane"]` nennt Ketten, die von selbst nachwehen. Laufen und Clips gibt es dann nicht, ein Skript legt den Körper mit `e:body(punkte)` auf eine Linie. `skald/creature` macht das entlang einer Flugbahn.

## anims/*.toml

Jede Bewegung ist eine Liste von Posen. Nicht genannte Werte bleiben wie in der Pose davor.

```toml
[hieb1]
base = "kampf"                 # Ausgangspose: die erste dieses Clips. Ohne Angabe die neutrale Haltung der Engine
loop = false
upper = false                  # true: Beine laufen weiter
key = [
  { t = 0.0 },
  { t = 0.20, ease = "raus", hand_r = [0.4, 0, 0], blade = [0.5, 0.6, 0.5], hips_rot = [-46, -4, 0] },
  { t = 0.32, ease = "rein", hand_r = [0, -0.26, -0.5], blade = [0, -0.1, -1], move = [0, 0.45] },
]
event = [{ t = 0.24, name = "an" }, { t = 0.45, name = "aus" }, { t = 0.5, name = "frei" }]
```

- Achsen der Figur: x rechts, y oben, vorne ist negatives z.
- `hand_l`, `hand_r`: Meter ab der Mitte zwischen den Schultern. Die Arme rechnet die Engine aus, `elbow_l/r` dreht die Ellbogen.
- `blade`, `blade_l`: wohin die Klinge zeigt, `roll` dreht sie um sich. `two` = 1: linke Hand fasst mit an. `grip`: Fäuste.
- `hips` verschiebt, `hips_rot`, `spine`, `chest`, `head` drehen (links/rechts, vor/zurück, seitlich).
- `foot_l/r = [x, y, z, drehung]`, `knees`: Knie nach außen. Füße passen sich dem Boden an.
- `move = [rechts, vorne]`: zurückgelegter Weg bis hierher.
- `ease`: weich (Vorgabe), rein, raus, linear, halt.
- Marken für das Kampfsystem: an, aus, frei, drehen_aus. Andere Namen kommen als Ereignis `anim` im Skript an.

## cutscenes/*.toml

```toml
[[shot]]
time = 3.5
from = [2, 1.6, 4]
to = [1, 1.6, 3]              # ohne: Kamera steht
look = "boss:head"            # Ding, Ding:Knochen oder [x,y,z]
look_to = "held:chest"        # Blick wandert
fov = 35
fov_to = 30
aperture = 0.6                # Tiefenschärfe
focus = "held:head"
cut = true                    # false: weich aus der letzten Ansicht
clear = true                  # steht etwas im Weg, dreht sich die Fahrt um das Blickziel
fade_in = 0.8
event = "eis"                 # ruft S.hook("eis", …)
anim = [{ who = "boss", clip = "erwachen", fade = 0.2 }]
sound = [{ name = "eis_bricht", t = 0.4 }]
line = [{ who = "Frostwächter", text = "…", t = 1.0 }]
```

Dazu `look_off`, `look_to_off` (Versatz zum Blickziel), `roll`, `linear`, `fade_out`; in `anim` auch `look`, `hold`, `speed`, in `sound` `vol`, `pitch`, in `line` `secs`, `voice`. `bars = false` oben in der Datei schaltet die schwarzen Balken ab.

Statt `from` und `to` geht ein Flug durch viele Punkte. Jeder Wert läuft weich durch die Punkte, die ihn nennen:

```toml
[[shot]]
key = [
  { t = 0, pos = [36, 33, 198], look = [18, 6, 90], fov = 54 },
  { t = 7, pos = [22, 13, 146], look = [22, 2, 70], env = { fog = 0.004 } },
]
```

Erlaubt sind `t`, `pos`, `look` (nur Punkte), `fov`, `roll`, `aperture`, `focus` (Meter), `env`, `event`. Hier löst `event` ein Ereignis für `on(name, f)` aus, bei gewöhnlichen Einstellungen ruft es den Haken aus `S.hook`.

## pictures.toml

`[[picture]]` mit `name`, `scene`, `at` (Sekunden), `cam`, `target`, `fov`, `eval`, `limit` (erlaubte Abweichung in Prozent), `max_ms`, `ui` (Oberfläche mitzeichnen, Vorgabe nein).

## Modelle: .skraw

`art/skraw.py` schreibt das Format aus numpy-Feldern: Punkte, Normalen, UV, Eckenfarben, Materialnamen, Knochen. Eckenfarben: Rot Verdeckung, Grün erzwungener Schnee, Blau Zufallswert, Alpha Maske der zweiten Lage (bei Nadeln und Gras: Wind).
