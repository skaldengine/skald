-- scene: glass
-- time: 26
-- Bot for `skald test`: decals come, fade and stick to things, veils can be painted on and off, mistakes are named.
local ghost, gem = world:find("ghost"), world:find("gem")
local fixed = fx:decal_count()
local from = ghost.pos
local step, since = 1, 0

local function expect(ok, what)
    if not ok then fail(what) end
end
local function refuses(f, word)
    local ok, message = pcall(f)
    expect(not ok, `should have been refused: {word}`)
    expect(string.find(tostring(message), word, 1, true) ~= nil, `unclear message: {message}`)
end

local steps = {
    -- The scene brings its own decals, scripts add more
    function()
        expect(fixed >= 12, `only {fixed} decals in the scene`)
        fx:decal({ material = "glass_blood", pos = v3(0, 0, 3), life = 2, fade = 1 })
        local chest = ghost.pos + UP * 1.2
        fx:decal({ on = ghost, material = "glass_blood", pos = chest, dir = v3(0, 0, -1), life = 2, fade = 1 })
        fx:decal({ on = gem, material = "glass_blood", pos = gem.pos })
        expect(fx:decal_count() >= fixed + 3, "new decals are missing")
        refuses(function() fx:decal({ material = "glass_wood" }) end, "decal")
        refuses(function() fx:decal({ material = "nothing" }) end, "missing")
        refuses(function() ghost:paint({ wood = "nothing" }) end, "missing")
        refuses(function() ghost:paint({ nothing = "glass_ghost" }) end, "no material")
        return true
    end,
    -- They fade, the one on the gem stays
    function()
        if since < 4 then return false end
        fx:clear_decals()
        return true
    end,
    function()
        if since < 0.2 then return false end
        expect(fx:decal_count() == fixed + 1, `{fx:decal_count()} decals, expected {fixed + 1}`)
        -- More than fit: the oldest go
        for k = 1, 9000 do
            fx:decal({ material = "glass_moss", pos = v3(rand(-5, 5), 0, rand(-9, 9)), size = v3(0.2, 0.2, 0.2) })
        end
        for k = 1, 40 do
            fx:decal({ on = gem, material = "glass_moss", pos = gem.pos })
        end
        return true
    end,
    function()
        if since < 0.2 then return false end
        expect(fx:decal_count() == 8192 + 24, `{fx:decal_count()} decals, expected 8216`)
        fx:clear_decals()
        ghost:paint({})
        return true
    end,
    -- The ghost walks its way, as a body of wood
    function()
        if since < 6 then return false end
        expect(fx:decal_count() < fixed + 40, "the decals were not cleared")
        expect(dist(ghost.pos, from) > 2, `the ghost does not walk, it is at {ghost.pos}`)
        ghost:paint({ wood = "glass_ghost", joint = "glass_ghost", cloak = "glass_ghost" })
        return true
    end,
}

return function(dt)
    since += dt
    local f = steps[step]
    if not f then
        pass("decals, veils and their mistakes behave")
    elseif f() then
        step, since = step + 1, 0
    end
    return {}
end
