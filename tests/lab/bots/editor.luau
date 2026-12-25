-- scene: editor
-- time: 40
-- Bot for `skald test`: walks through the hall to the crystal. Fails if a column floats or the way is blocked.
local hero, crystal = world:find("hero"), world:find("crystal")
local way = { v3(-1.3, 0, 5), v3(-1.3, 0, -1), v3(0, 0, -3.4) }
local k, since = 1, 0

local pillars = 0
for _, e in world:all("column") do
    pillars += 1
    local off = e.pos.y - world:ground(e.pos.x, e.pos.z)
    if math.abs(off) > 0.05 then fail(`a column stands {off} m above the ground`) end
end
if pillars ~= 6 then fail(`{pillars} columns, expected 6`) end

return function(dt)
    since += dt
    if since > 12 then fail(`stuck on the way to point {k} at {hero.pos}`) end
    if dist(flat(hero.pos), way[k]) < 0.3 then
        k, since = k + 1, 0
        if not way[k] then
            if dist(flat(hero.pos), flat(crystal.pos)) > 2 then fail("the crystal is not at the end of the hall") end
            pass(`at the crystal after {math.floor(time.now)} s`)
            return {}
        end
    end
    local d, ahead = vector.normalize(way[k] - flat(hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
