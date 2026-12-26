local combat = require("skald/combat")
local one, walkers = 1, require("skald/crowd")
local state = fighter.state
if state == "dead" or fighter.state ~= "free" then return end
local way = "an"
tween(door, { ease = "smooth" })
smith:play("hieb") -- the clip is called "hieb"
audio:play(quiet or "swing", { pos = p })
boom({ "funke", "staub" })
fx:emitter({ kind = if wet then "spray" else "cinders" }, lamp)
print(`{e.name}_weapon`, e.name .. "_weapon")
world:find("smith_weapon").visible = false
world:spawn({ name = "alte_waffe", model = "rost_waffe" })
world:find("alte_waffe").visible = true
walkers.walk(smith, way)
walkers.walk(smith, { points = path, stops = { [2] = { look = door } }, done = function() end })
walkers.lens = 1
notes.marker = "frei"
smith:act("slash", { ["until"] = "on" })
