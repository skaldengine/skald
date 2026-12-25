local crate = world:find("crate")
local seconds = 0

function tick(dt)
    seconds += dt
    crate.pos = v3(0, 0.4 + seconds, 0)
end
