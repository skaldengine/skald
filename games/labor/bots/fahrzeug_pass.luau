-- scene: fahrzeug_pass
-- time: 260
-- Bot for `skald test`: three cars drive the stage over the pass of the land. The first has to arrive, nobody may fall
-- through the ground, and the wheels have to find the surfaces of the land.
local race = require("skald/race")
local player = world:find("player")
local found, still = {}, 0
return function()
    for _, p in race.order() do
        local c = p.car.car
        local floor = world:ground(c.pos.x, c.pos.z)
        -- Over the river the road is a bridge, high above the ground
        if c.pos.y < floor - 1.5 then fail(`{p.car.name} is under the ground at {c.pos}, {c.along} m`) end
        for _, w in c.wheels do
            if w.surface then found[w.surface] = true end
        end
    end
    local c = player.car
    still = if race.state == "racing" and race.clock > 5 and c.speed < 1 then still + 1 / 60 else 0
    if still > 14 then fail(`the player is stuck at {c.pos}, {c.along} m`) end
    if race.state ~= "finished" then
        if time.now > 250 then fail(`nobody finished, the player is at {c.along} m`) end
        return {}
    end
    if not found.asphalt then fail("no wheel ever stood on the road") end
    local names = {}
    for n in found do
        table.insert(names, n)
    end
    table.sort(names)
    pass(`stage in {string.format("%.1f", c.last or 0)} s, surfaces: {table.concat(names, ", ")}`)
end
