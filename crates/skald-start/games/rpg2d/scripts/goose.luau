-- Bishop. Under the hill he waits among the crates, then he follows the hero until he sees Pim
local topdown = require("skald/topdown")
local parts = require("skald/parts")
local dialogue = require("skald/dialogue")
local people = require("people")
local hero = require("hero")
local show = require("show")
local G = {}
local e = world:find("goose")
local bird = topdown.new(e, { speed = 5.0, accel = 20, brake = 26, roll_speed = 0 })
local home = e.pos -- in the village: his place at the pond
local village = world.scene == "start"
local trail, meeting = {}, false

function G.honk(loud)
    bird:hold(0.45, "honk")
    show.sound("honk", loud or 0.6, rand(0.92, 1.08))
end
on("honk", function() G.honk() end)

function G.start()
    local with = facts.goose.found and not facts.goose.home
    local here = if village then facts.goose.found else with or not facts.goose.found
    e.visible = here
    e:collider(here)
    if with then e:teleport(hero.who.pos + v2(-0.9, 0.1)) end
    if here then people.talk(e, "Honk", "goose", nil, 1.1) end
end

-- He walks where the hero has walked, so he never gets stuck
local function follow()
    local at = hero.who.pos
    if #trail == 0 or select(2, show.way(trail[#trail], at)) > 0.4 then table.insert(trail, at) end
    if #trail > 40 then table.remove(trail, 1) end
    local _, far = show.way(e.pos, at)
    if far > 9 then
        e:teleport(trail[1])
        far = 0
    end
    while #trail > 1 and select(2, show.way(e.pos, trail[1])) < 0.5 do
        table.remove(trail, 1)
    end
    if far < 1.5 or #trail == 0 then return { x = 0, y = 0 } end
    local way = show.way(e.pos, trail[1])
    local k = clamp((far - 1.2) / 1.4, 0.4, 1)
    return { x = way.x * k, y = way.y * k }
end
local function toward(at)
    local way, far = show.way(e.pos, at)
    return if far > 0.25 then { x = way.x, y = way.y } else { x = 0, y = 0 }
end
local function meet(pim)
    meeting = true
    go(function()
        dialogue.play("pim/look")
        G.honk(0.8)
        show.sparks(pim.pos + v2(0, 1.2), 30, show.red, 2)
        facts.goose.home = true
        parts.remove(e, "use")
        wait(1.4)
        people.talk(e, "Honk", "goose", nil, 1.1)
    end)
end
local idle = 4
function G.step(dt)
    if not e.visible then return end
    local want = { x = 0, y = 0 }
    if facts.goose.home then
        want = toward(home)
    elseif facts.goose.found then
        want = follow()
        local pim = village and world:find("pim")
        if pim and not meeting and not dialogue.active and hero.state == "play" then
            local _, far = show.way(e.pos, pim.pos)
            if far < 3.6 then meet(pim) end
        end
    else
        -- Not found yet: one hears him from the next room
        idle -= dt
        local _, far = show.way(e.pos, hero.who.pos)
        if idle < 0 and far < 16 and not dialogue.active then
            idle = rand(4, 7)
            G.honk(clamp(0.55 - far * 0.03, 0.06, 0.5))
        end
    end
    if dialogue.active then want = { x = 0, y = 0 } end
    bird:step(dt, want)
end

return G
