-- scene: surfaces_lacquer
-- time: 25
-- Bot for `skald test`: every shape wears its paint, and rain can be switched on.
local pressed = false
return function(dt)
    if #world:all("form") ~= 8 then fail("eight painted shapes are expected") end
    if time.now > 2 and not pressed then
        pressed = true
        return { use = true }
    end
    if world.weather.wet > 0.5 then pass("eight paints, rain makes them wet") end
    return {}
end
