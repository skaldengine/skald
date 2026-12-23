-- scene: gelaende
-- time: 45
-- The camera flies along the road through the whole valley. Also good for measuring how the landscape keeps up:
-- skald --game labor play --bot gelaende_flight --bench 30 --no-vsync
local began = time.now
local far, last = 0, nil

return function(dt)
    local t = time.now - began
    local high = cam.pos.y - world:ground(cam.pos.x, cam.pos.z)
    if high < 0.5 then fail(`the camera is {high} m above the ground at {cam.pos}`) end
    if last and t > 2 then far += vector.magnitude(cam.pos - last) end
    last = cam.pos
    if t > 30 then
        if far < 500 then
            fail(`the camera only flew {far} m`)
        else
            pass(`{math.floor(far)} m flown`)
        end
    end
    return { use = t > 0.5 and t < 0.6 }
end
