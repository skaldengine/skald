-- scene: wasser_kueste
-- time: 60
-- Bot for `skald test`: the swell has to arrive at the beach as waves that run up and leave it dry again, the boat has to
-- ride on them, and the sea far outside must not be calmer than the sea that is calculated.
local boat = world:find("boat")
local wet, dry, steps = 0, 0, 0
local high, low, out_high, out_low = -9, 9, -9, 9
local up, down = -9, 9

return function()
    if time.now < 12 then return {} end
    steps += 1
    -- A place on the beach that only the larger waves reach
    if world:water(0, 9.5, 0.6) then wet += 1 else dry += 1 end
    local near, far = world:water(0, -30, 0), world:water(0, -400, 0)
    if not near or not far then
        fail("there is no sea")
        return {}
    end
    high, low = math.max(high, near.y), math.min(low, near.y)
    out_high, out_low = math.max(out_high, far.y), math.min(out_low, far.y)
    up, down = math.max(up, boat.pos.y), math.min(down, boat.pos.y)
    if boat.pos.y < -5 then fail(`the boat sank to {boat.pos}`) end
    if time.now < 50 then return {} end
    if high - low < 1 then fail(`the waves in front of the beach are only {high - low} m high`) end
    if out_high - out_low < 1.2 then fail(`the open sea is only {out_high - out_low} m high`) end
    if up - down < 0.8 then fail(`the boat only moves {up - down} m`) end
    if wet == 0 then fail("no wave runs up the beach") end
    if dry == 0 then fail("the beach never falls dry") end
    pass(`waves of {math.floor((high - low) * 100)} cm, beach wet {math.floor(wet / steps * 100)} % of the time`)
end
