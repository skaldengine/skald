local combat = require("skald/combat")
local one, walkers = 1, require("skald/crowd")
local state = fighter.state
if state == "tot" or fighter.state ~= "frei" then return end
local way = "an"
tween(door, { ease = "weich" })
smith:play("hieb") -- the clip is called "hieb"
audio:play(quiet or "hieb", { pos = p })
boom({ "funke", "staub" })
fx:emitter({ kind = if wet then "gischt" else "glut" }, lamp)
print(`{e.name}_waffe`, e.name .. "_waffe")
world:find("smith_waffe").visible = false
world:spawn({ name = "alte_waffe", model = "rost_waffe" })
world:find("alte_waffe").visible = true
walkers.walk(smith, way)
walkers.walk(smith, { punkte = path, halt = { [2] = { blick = door } }, ende = function() end })
walkers.linse = 1
notes.marker = "frei"
smith:act("slash", { ["until"] = "an" })
