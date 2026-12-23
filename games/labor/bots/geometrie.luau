-- scene: geometrie
-- time: 60
-- Bot for `skald test`: a million copies are there, and the hero runs 90 metres along the creek on solid ground.
local COPIES, WAY = 1000000, 90

-- The middle of the creek, the same line as in art/labor/geometrie/tal.py
local function creek(z)
    return 46 * math.sin(z / 171) + 21 * math.sin(z / 67 + 1.3) + 5 * math.sin(z / 23)
end

return function()
    local hero = world:find("hero")
    if not store.from then
        local n = world:copies()
        if n < COPIES then fail("only " .. n .. " scattered copies, expected at least " .. COPIES) end
        if world:copies("geometrie_wiese0", hero.pos, 40) < 100 then fail("no meadow around the hero") end
        store.from = hero.pos.z
    end
    local gap = math.abs(hero.pos.y - world:ground(hero.pos.x, hero.pos.z))
    if time.now > 1 and gap > 0.6 then fail(string.format("the hero is %.2f m away from the ground", gap)) end
    if store.from - hero.pos.z > WAY then pass("ran along the creek in " .. math.floor(time.now) .. " s") end
    local z = hero.pos.z - 4
    local d = vector.normalize(flat(v3(creek(z), 0, z) - hero.pos))
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = true }
end
