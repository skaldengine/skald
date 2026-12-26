-- A market: rounds in both directions, a way there and back, stops with a look and a greeting, children and a giant.
local crowd = require("skald/crowd")
local M = { people = {}, ends = 0 }
_G.market = M

local COLOURS = { "crowd_red", "crowd_ochre", "crowd_blue", "ai_green", "ai_brown" }
local well, smithy = world:find("well"), world:find("smithy")

local function person(name, big, way)
    local colour, scarf = COLOURS[#M.people % #COLOURS + 1], COLOURS[(#M.people + 2) % #COLOURS + 1]
    local e = world:spawn({
        name = name,
        character = "ai_people",
        pos = way.points[1],
        scale = big,
        paint = { ai_w_cloak = colour, ai_w_scarf = scarf, ai_w_fur = "ai_fur" },
    })
    local w = crowd.walk(e, way)
    table.insert(M.people, { e = e, w = w, big = big, track = 0, last = e.pos, stands = 0 })
    return e
end

local function lap(r)
    local p = {}
    for i = 0, 7 do
        local a = i * 45
        table.insert(p, dir_of(a) * (r + 0.7 * math.sin(i * 2.4)) + UP * 0.14)
    end
    return p
end

function start()
    local outside, inside = lap(6.4), lap(3.4)
    local stops = { [3] = { secs = 3.2, clip = "waving", look = well }, [6] = { secs = 2 } }
    for i = 0, 5 do
        local big = ({ 1.0, 0.94, 0.62, 1.05, 0.70, 0.98 })[i + 1]
        local way = { points = outside, ring = true, start = i / 6, speed = 1.0 + 0.09 * (i % 4) }
        way.stops = if i % 2 == 0 then stops else nil
        person("round" .. i, big, way)
    end
    for i = 0, 3 do
        local way = { points = outside, ring = true, dir = -1, start = (i + 0.4) / 4, speed = 1.25 }
        person("against" .. i, 0.92 + 0.05 * i, way)
    end
    for i = 0, 3 do
        person("inner" .. i, 0.96, { points = inside, ring = true, start = i / 4, speed = 0.9, side = 0 })
    end
    local alley = { v3(-10.6, 0, 2.4), v3(-7.6, 0.14, -1.5), v3(-6.6, 0.14, -6.2), v3(-4.2, 0, -10.6) }
    for i = 0, 2 do
        person("lane" .. i, 1.0, {
            points = alley,
            start = i * 0.4,
            speed = 1.4,
            stops = { [4] = { secs = 2.5, clip = "talk", look = smithy } },
            done = function() M.ends += 1 end,
        })
    end
    for i = 0, 1 do
        local planks = { v3(16.5, 0.42, -6.2), v3(16.7, 0.42, -1.5), v3(16.5, 0.42, 3.2) }
        person("planks" .. i, if i == 0 then 1.22 else 0.66, { points = planks, start = 0.2 + 0.6 * i, speed = 0.9 })
    end
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
end

local t = 0
function tick(dt)
    crowd.update(dt)
    for _, p in M.people do
        p.track += dist(p.e.pos, p.last)
        p.last = p.e.pos
        p.stands = if p.w.wait > 0 then p.stands + dt else p.stands
    end
    if input:pressed("use") then M.still = not M.still end
    if not M.still then t += dt end
    local a = 30 + t * 3
    cam.pos = dir_of(a + 180) * -13.5 + UP * 2.5
    cam.target = UP * 0.9
end
