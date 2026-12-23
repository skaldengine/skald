"""Himmel, Regeln und Landschaft um den Hof herum"""

KOPF = """# Demolition yard: everything here is held, broken or thrown by physics. Written by art/labor/physik/szene.py,
# but meant to be read and changed by hand. Keys: skald docs physics
[env]
sun_angle = 128
sun_height = 31
sun_color = [1.0, 0.78, 0.55]
sun_strength = 8.0
sun_size = 1.2
moon = false
sky = 0.95
clouds = 0.5
aurora = 0.0
zenith = [0.060, 0.145, 0.350]
horizon = [0.46, 0.45, 0.46]
fog = 0.0030
fog_height = 12
exposure = 1.0
contrast = 1.12
vignette = 0.3
wind = 1.1
snowfall = 0.0
snow_cover = 0.0

[camera]
pos = [6.4, 2.9, 13.6]
target = [-0.9, 1.9, -1.5]
fov = 50

[physics]
steps = 1
iterations = 6
debris = 900
debris_time = 40

[[entity]]
name = "terrain"
model = "terrain"
[[entity]]
name = "mountains"
model = "mountains"
rt = false
[[entity]]
name = "yard"
model = "physik_pflaster"
collider = { shape = "box", size = [10, 0.1, 10], offset = [0, -0.092, 0], material = "stone" }
"""

REST = """[[scatter]]
models = ["meadow0", "meadow1", "meadow0"]
count = 1700
seed = 3
radius = [10.2, 34]
center = [0, 0]
scale = [0.8, 1.35]
spacing = 0.85
clump = 0.35
align = 0.9
max_slope = 34
wind = true
rt = false
[[scatter]]
models = ["rock0", "rock1", "rock2"]
count = 60
seed = 5
radius = [13, 80]
scale = [0.25, 1.9]
sink = 0.22
align = 0.6
tilt = 14
spacing = 1.6
clump = 0.4
[[scatter]]
models = ["tree0", "tree1", "tree0"]
count = 230
seed = 9
radius = [20, 116]
scale = [0.75, 1.45]
sink = 0.1
align = 0.0
tilt = 3
spacing = 3.4
clump = 0.75
max_slope = 38
wind = true
collide = 0.3
"""
