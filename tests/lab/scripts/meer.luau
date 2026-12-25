-- Belongs to scenes/meer.toml. The wind rises, falls and rises again, and the sea follows. The camera stays beside the
-- boat and never goes under a crest.
local boat = world:find("boat")
local TIMES = { { "windy", 30 }, { "gale", 40 }, { "fair", 40 } }
local EYE = v3(6.5, 3.0, 9.5)

local function days()
    wait(20)
    while true do
        for _, t in TIMES do
            world.weather:set(t[1], 15)
            wait(t[2])
        end
    end
end

function start()
    go(days)
end

function tick(dt)
    local free = math.abs(input.x) + math.abs(input.y) < 0.1
    boat:sail(if free then 0.8 else input.y, if free then 0.05 else input.x)
    local at = boat.pos + EYE
    local w = world:water(at.x, at.z, at.y)
    if w then at = v3(at.x, math.max(at.y, w.y + 1.2), at.z) end
    cam.pos = damp(cam.pos, at, 3, dt)
    cam.target = damp(cam.target, boat.pos + v3(0, 0.6, 0) + dir_of(boat.yaw) * 4, 4, dt)
end
