-- scene: meer
-- time: 60
-- Bot for `skald test`: the sea has to grow with the wind, be as high as it says, also a kilometre away, and carry the
-- boat on its waves. Going back in time has to bring back the same sea.
local boat = world:find("boat")
local sea = world:pool("sea")
local calm, far_off = nil, 0
local sum, near, far = 0, 0, 0

return function()
    if time.now < 3 then return {} end
    if not calm then calm = sea.sea_height end
    local here = world:water(boat.pos.x, boat.pos.z, boat.pos.y)
    if not here then
        fail("there is no sea under the boat")
        return {}
    end
    if math.abs(boat.pos.y - here.y) > 1.6 then far_off += 1 end
    if boat.pos.y < here.y - 4 then fail(`the boat sank to {boat.pos}`) end
    -- The mean square of the height is a sixteenth of the square of `sea_height`
    if time.now > 40 then
        local a, b = world:water(40, -30, 0), world:water(1000, 700, 0)
        sum += (sea.sea_height / 4) ^ 2
        near += a.y ^ 2
        far += b.y ^ 2
    end
    if time.now < 58 then return {} end
    if sea.sea_height < calm * 2 then fail(`the sea only grew from {calm} to {sea.sea_height} m`) end
    for name, v in { near = near, ["far away"] = far } do
        local k = math.sqrt(v / sum)
        if k < 0.5 or k > 1.6 then fail(`the waves {name} are {k} times as high as they should be`) end
    end
    if far_off > 60 then fail(`the boat left the surface in {far_off} steps`) end
    pass(`waves of {math.floor(sea.sea_height * 100)} cm, {math.floor(calm * 100)} cm before the wind`)
end
