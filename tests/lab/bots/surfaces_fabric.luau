-- scene: surfaces_fabric
-- time: 25
-- Bot for `skald test`: cloth, bolts and beds stand there, the camera changes sides, and rain can be switched on.
local step = 0
return function(dt)
    if #world:all("cloth") ~= 6 or #world:all("bolt") ~= 3 then fail("six cloths and three bolts are expected") end
    if #world:all("field") ~= 4 then fail("four beds of soil and grain are expected") end
    if time.now > 2 and step == 0 then
        step = 1
        return { heavy = true }
    end
    if time.now > 3 and step == 1 then
        step = 2
        if cam.pos.z < 10 then fail("F should walk to the fields") end
        return { use = true }
    end
    if world.weather.wet > 0.5 then pass("cloth and fields stand there, rain makes them wet") end
    return {}
end
