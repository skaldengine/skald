-- 2D im Pixelstil: Figur mit skald/platformer, Funken zum Einsammeln, schwebender Staub im Licht.
local hero = require("skald/platformer").new(world:find("hero"), { jumps = 2, dashes = 1 })
local home = hero.who.pos

local function dust(what, count)
    fx:burst({
        kind = "staub",
        pos = hero.who.pos + v2(0, 0.1),
        count = count,
        area = v3(0.3, 0.05, 0),
        vel = v2(0, 0.6),
        spread = what,
        size = 0.07,
        life = 0.4,
        color = { 0.45, 0.6, 0.6, 0.7 },
    })
end
hero:on("land", function(speed) dust(1.2, math.floor(speed)) end)
hero:on("jump", function() dust(0.8, 5) end)
hero:on("air_jump", function() dust(1.6, 10) end)
hero:on("dash", function() cam:shake(0.12) end)

on("touch", function(e)
    if not e.who.alive or not table.find(e.who.tags, "ember") then return end
    fx:burst({ kind = "funke", pos = e.who.pos, count = 26, spread = 4, size = 0.05, life = 0.5,
        gravity = 3, color = { 4, 2, 0.6, 1 } })
    store.embers = (store.embers or 0) + 1
    e.who:remove()
end)

function start()
    -- Schwebeteilchen, die im Licht der Lampen aufleuchten
    fx:emitter({
        kind = "staub",
        pos = v2(24, 8),
        area = v3(26, 8, 0),
        rate = 40,
        vel = v2(0.1, 0.05),
        spread = 0.15,
        size = 0.03,
        life = 6,
        drag = 0,
        color = { 0.8, 0.9, 1, 0.8 },
    })
end

function tick(dt)
    hero:step(dt)
    if hero.who.pos.y < -3 then
        hero.who:teleport(home)
        canvas:jump()
    end
end
