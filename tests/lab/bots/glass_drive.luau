-- scene: glass_drive
-- time: 12
-- Bot for `skald test`: the car drives, it rains, and the wipers go up to the end of their swing and back to rest.
local car, blade = world:find("car"), world:find("wiper0")
local since, first, high, low = 0, car.pos.z, 0, 1e9

return function(dt)
    since += dt
    if since < 1 then return {} end
    -- The blade points to the left at rest and up when it has gone all the way
    local lift = blade.right.y
    high, low = math.max(high, lift), math.min(low, lift)
    if since < 6 then return {} end
    if first - car.pos.z < 40 then fail(`the car only came {first - car.pos.z} m far`) end
    if world.weather.rain < 0.1 then fail("it should rain") end
    if high < 0.5 or low > 0.05 then fail(`the wiper swings from {low} to {high}`) end
    pass("the car drives through the rain and the wipers swing")
    return {}
end
