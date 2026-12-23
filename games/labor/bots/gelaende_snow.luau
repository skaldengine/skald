-- scene: gelaende
-- time: 60
-- High up, where snow lies, the hero walks an arc and leaves tracks. Look at them with
-- skald --game labor film --bot gelaende_snow --from 11.9 --to 12 -o cache/snow
local hero = world:find("hero")
local began, from

-- The flattest place above the trees
local function snow_field()
    local best, low
    for x = -1900, 1900, 40 do
        for z = -1900, 1900, 40 do
            local h = world:ground(x, z)
            if h < 600 or h > 1100 then continue end
            local uneven = 0
            for k = 0, 7 do
                local a = k * math.pi / 4
                uneven = math.max(uneven, math.abs(world:ground(x + math.cos(a) * 14, z + math.sin(a) * 14) - h))
            end
            if not low or uneven < low then best, low = v3(x, h, z), uneven end
        end
    end
    return best
end

return function(dt)
    if not began then
        from = snow_field()
        if not from then fail("there is no place above 600 m") end
        hero.pos = from + v3(0, 0.3, 0)
        began, store.quiet = time.now, true
        return {}
    end
    local t = time.now - began
    local high = hero.pos.y - world:ground(hero.pos.x, hero.pos.z)
    if high < -0.3 then fail(`the hero is {-high} m below the snow at {hero.pos}`) end
    if t > 14 then
        local way = vector.magnitude(flat(hero.pos - from))
        if way > 60 or way < 0.5 then fail(`the hero ended {way} m from where the arc began`) end
        pass(`an arc in the snow at {math.floor(hero.pos.y)} m`)
    end
    return { x = math.cos(t * 0.35), y = math.sin(t * 0.35) }
end
