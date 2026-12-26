-- scene: surfaces_abrasion
-- time: 25
-- Bot for `skald test`: crates, drums and girders stand there, and rain can be switched on.
local pressed = false
return function(dt)
    if #world:all("steel") ~= 6 then fail("six things of painted steel are expected") end
    if time.now > 2 and not pressed then
        pressed = true
        return { use = true }
    end
    if world.weather.wet > 0.5 then pass("six things of worn steel, rain makes them wet") end
    return {}
end
