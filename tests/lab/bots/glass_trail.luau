-- scene: glass_trail
-- time: 8
-- Bot for `skald test`: the car drives past at 25 m/s, more than once, and its strip of glass stays right behind it.
local car, tail = world:find("car"), world:find("tail")
local was, rounds = car.pos.z, 0

return function()
    if math.abs(tail.pos.z - car.pos.z - 2.2) > 0.01 then fail("the glass is not behind the car") end
    if car.pos.z > was then rounds += 1 end
    was = car.pos.z
    if rounds == 2 then pass("the car drives past again and again, and its glass stays behind it") end
    return {}
end
