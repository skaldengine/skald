-- Nur zum Begutachten einzelner Modelle, siehe art/schau.py
local creature = require("skald/creature")

function start()
    world.fade = 1
    local d = world:spawn({ name = "drache", character = "drache", pos = { 0, 12, 40 }, snow = 0, glow = 1 })
    creature.fly(d, {
        keys = {
            { 0, v3(40, 14, 70) },
            { 4, v3(0, 10, 45) },
            { 8, v3(-45, 14, 60) },
            { 12, v3(-40, 18, 110) },
            { 16, v3(20, 16, 110) },
            { 20, v3(50, 14, 65) },
        },
        t = 6,
        legs = { "leg_fl", "leg_fr", "leg_hl", "leg_hr" },
        jaw = "jaw",
    })
end

function tick(dt) creature.update(dt) end
