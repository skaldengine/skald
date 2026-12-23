-- scene: augen
-- time: 40
-- Bot for `skald test`: the mistakes of the gallery must still be there, otherwise `skald inspect` has nothing to find.
-- It walks through the chest without a collider and is stopped by the wall behind it. `python scripts/test_inspect.py`
-- compares what `inspect` finds with the list in scripts/augen.luau.
local hero = world:find("hero")
local wall = world:find("good_wall")
local skater = world:find("bad_skater")
local ghost = world:find("bad_ghost")
local least, most = 1e9, -1e9
local through = false

local function to(p)
    local d, ahead = vector.normalize(flat(p - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end

return function()
    for name in EXPECTED do
        if not world:find(name) then fail(`{name} is gone from the gallery`) end
    end
    least, most = math.min(least, skater.pos.x), math.max(most, skater.pos.x)
    if dist(flat(hero.pos), flat(ghost.pos)) < 0.3 then through = true end
    if not through then
        if time.now > 15 then fail("cannot walk through bad_ghost, it must have no collider") end
        return to(ghost.pos)
    end
    -- Straight at the wall: it must hold
    if hero.pos.z < wall.pos.z then fail("walked through good_wall") end
    if time.now > 25 then
        if hero.pos.z > wall.pos.z + 1.5 then fail(`never reached the wall, stands at {hero.pos}`) end
        if most - least < 2 then fail("bad_skater does not move any more") end
        pass("all mistakes are in place")
    end
    return to(wall.pos)
end
