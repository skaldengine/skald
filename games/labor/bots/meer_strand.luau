-- scene: meer_strand
-- time: 40
-- Bot for `skald test`: waves are high outside and small at the beach, and a boat between them rides on what is there.
local boat = world:find("boat")
local out_high, out_low, in_high, in_low = -9, 9, -9, 9

return function()
    if time.now < 4 then return {} end
    local far, near = world:water(0, -140, 0), world:water(0, 2, 0)
    if not far or not near then
        fail("there is no sea")
        return {}
    end
    out_high, out_low = math.max(out_high, far.y), math.min(out_low, far.y)
    in_high, in_low = math.max(in_high, near.y), math.min(in_low, near.y)
    if boat.pos.y < -5 then fail(`the boat sank to {boat.pos}`) end
    if time.now < 38 then return {} end
    if out_high - out_low < 1 then fail(`the sea outside is only {out_high - out_low} m high`) end
    if in_high - in_low > (out_high - out_low) * 0.6 then fail(`waves of {in_high - in_low} m stand on the beach`) end
    pass(`{math.floor((out_high - out_low) * 100)} cm outside, {math.floor((in_high - in_low) * 100)} cm at the beach`)
end
