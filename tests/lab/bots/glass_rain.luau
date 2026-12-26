-- scene: glass_rain
-- time: 12
-- Bot for `skald test`: it rains, panes stop bodies and rays like walls, the open doorway and the missing pane do not.
local door = world:find("door")
local since, swing = 0, { 1e9, -1e9 }

local function expect(ok, what)
    if not ok then fail(what) end
end
local function free(from, dir, reach)
    local hit = world:ray(from, dir, reach)
    return hit == nil, hit
end

return function(dt)
    since += dt
    swing[1], swing[2] = math.min(swing[1], door.yaw), math.max(swing[2], door.yaw)
    if since < 5 then return {} end
    expect(world.weather.rain > 0.1, `it should rain, rain is {world.weather.rain}`)
    expect(world.weather.wet > 0.5, `everything should be wet, wet is {world.weather.wet}`)
    local eye = v3(0, 1.7, 1.4)
    for _, dir in { v3(1, 0, 0), v3(-1, 0, 0), v3(0, 0, -1), UP } do
        expect(not free(eye, dir, 8), `nothing stops a ray towards {dir}`)
    end
    local _, pane = free(v3(-1.0, 1.75, 0.3), v3(-1, 0, 0), 3)
    expect(pane and math.abs(pane.pos.x + 2.6) < 0.06, "the pane beside the table is not where it should be")
    expect(free(v3(0, 1.2, 0), v3(0, 0, 1), 7), "the doorway is blocked")
    expect(swing[2] - swing[1] > 2, "the door does not move in the wind")
    pass("it rains, glass holds, the doorway is open")
    return {}
end
