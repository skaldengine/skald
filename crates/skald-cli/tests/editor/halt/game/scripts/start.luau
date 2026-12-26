local cube = world:find("cube")
local seconds = 0
local function place(angle)
    local side = math.sin(angle) * 1.4
    cube.pos = v3(side, 0.4, math.cos(angle) * 1.4)
end
function tick(dt)
    seconds += dt
    place(seconds)
end
