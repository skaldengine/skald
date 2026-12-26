-- Belongs to scenes/door.toml. Door, switch, lift and lanterns work by themselves, this only moves the hero and counts.
local player = require("skald/player")
local score = require("skald/score")
local board = require("skald/board")

player.new(world:find("hero"), { kind = "third", view = { dist = 3.6, pitch = 10 } })

on("entered", function(ev)
    if ev.name == "goal" then board.banner("Through", 3) end
end)

function draw()
    board.count(score.get("lanterns"), { at = "top right", icon = "star" })
end
