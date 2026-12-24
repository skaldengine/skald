-- The lights of Tallow: dark until the great lamp burns again, and the moment it does
local board = require("skald/board")
local dialogue = require("skald/dialogue")
local save = require("skald/save")
local parts = require("skald/parts")
local hero = require("hero")
local show = require("show")
local L = {}
local beacon = world:find("beacon")
local HEAD = v2(0, 4.2) -- where the light sits, above the foot of the great lamp
local DARK, WARM = { 0.17, 0.20, 0.38 }, { 0.30, 0.28, 0.40 }
local BEACON = 3.2
local POWER = { lamp = 1.5, house = 1.3 }

local list = {} -- lanterns and houses, the nearest to the great lamp first
for what, power in POWER do
    for _, e in world:all(what) do
        local _, far = show.way(beacon.pos, e.pos)
        table.insert(list, { e = e, power = power, far = far })
    end
end
table.sort(list, function(a, b) return a.far < b.far end)

local function light(e, power)
    e:play(if power > 0 then "lit" else "dark")
    e:light({ power = power })
end
local function air(k)
    local c = {}
    for i = 1, 3 do
        c[i] = lerp(DARK[i], WARM[i], k)
    end
    canvas:set({ ambient = c })
    canvas:air(2, { amount = 0.25 * k })
end

-- As it has to look when the scene begins
function L.start()
    local on_ = facts.lamp.lit
    light(beacon, if on_ then BEACON else 0)
    for _, l in list do
        light(l.e, if on_ then l.power else 0)
    end
    air(if on_ then 1 else 0)
end

local function kindle()
    hero.state = "still"
    save.hold(true)
    canvas.follow = beacon
    local flame, to = hero.flame(), beacon.pos + HEAD
    local from = flame.pos
    show.sound("chime", 0.5, 0.75)
    tween(1.8, function(k)
        local s = smooth(k)
        flame.pos = lerp(from, to, s) + v2(math.sin(k * 9) * 0.9 * (1 - k), math.sin(k * math.pi) * 0.9)
        flame:light({ power = 1.7 + k * 1.5 })
    end)
    flame:remove()
    facts.lamp.lit = true
    light(beacon, BEACON)
    canvas:shock(to, { strength = 1, size = 16, secs = 1.6 })
    show.flash({ 1, 0.85, 0.6 }, 0.45, 0.9)
    show.sparks(to, 120, show.gold, 7)
    show.sound("win", 0.8)
    show.sound("boom", 0.25, 1.4)
    cam:shake(0.25)
    go(function() tween(3, function(k) air(smooth(k)) end) end)
    -- Every other light was once lit from this one, so they wake one after the other
    local gone = 0
    for i, l in list do
        local at = l.far / 9
        if at > gone then
            wait(at - gone)
            gone = at
        end
        light(l.e, l.power)
        show.sparks(l.e.pos + v2(0, 1.8), 16, show.gold, 2.5)
        show.sound("chime", 0.35, 0.9 + i * 0.07)
    end
    wait(0.8)
    board.banner("Tallow", 3, { small = "Population 31. All of them outside" })
    wait(1.6)
    canvas.follow = hero.who
    hero.state = "play"
    save.hold(false)
    save.auto("Tallow")
    dialogue.bark("pim/cheer")
end
-- The great lamp offers itself once the hero has something to give it
function L.offer()
    parts.remove(beacon, "use")
    parts.add(beacon, "use", {
        text = "Give it back its light",
        reach = 2.6,
        offset = v3(0, 1.4, 0),
        free = function() return not facts.lamp.lit and require("skald/bag").has("light") end,
        run = function() go(kindle) end,
    })
end

return L
