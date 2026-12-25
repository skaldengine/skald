-- scene: bewegung_menge
-- time: 30
-- Bot for `skald test`: 200 figures walk about for eight seconds. The line below its result says what they cost.
local t = 0
return function(dt)
    t += dt
    if t > 8 then pass(`{store.people} figures`) end
    return {}
end
