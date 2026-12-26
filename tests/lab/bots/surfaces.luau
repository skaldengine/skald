-- scene: surfaces
-- time: 40
-- Bot for `skald test`: the wall gets wet in the rain and dries again, and the key swaps it for the plain one.
local weather, wall, plain = world.weather, world:find("wall"), world:find("plain")
local wet, swapped = 0, false

return function(dt)
    wet = math.max(wet, weather.wet)
    if wall.visible == plain.visible then fail("exactly one of the two walls has to be visible") end
    if time.now > 5 and not swapped then
        swapped = true
        return { use = true }
    end
    if time.now > 6 and time.now < 6.1 and wall.visible then fail("the key did not swap the wall") end
    if time.now > 36 then
        if wet < 0.8 then fail(`the wall only got {wet} wet`) end
        if weather.wet > wet - 0.3 then fail(`after the rain it is still {weather.wet} wet`) end
        pass(`up to {wet} wet, {weather.wet} at the end`)
    end
    return {}
end
