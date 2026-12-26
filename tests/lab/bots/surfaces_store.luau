-- scene: surfaces_store
-- time: 25
-- Bot for `skald test`: 24 samples and two long walls stand there, and rain can be switched on.
local pressed = false
return function(dt)
    if #world:all("sample") ~= 24 then fail("24 samples are expected") end
    if not world:find("long_brick") or not world:find("long_plaster") then fail("a long wall is missing") end
    if time.now > 2 and not pressed then
        pressed = true
        return { use = true }
    end
    if world.weather.wet > 0.5 then pass("24 surfaces from stock, rain makes them wet") end
    return {}
end
