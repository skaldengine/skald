-- scene: spieltest
-- time: 60
-- Bot for `skald test`: knows the three mistakes of the bridge, walks around them and lights the beacon.
local way = { v3(-1.7, 9, 13), v3(-1.7, 9, 5), v3(3.4, 9, 1), v3(3.4, 9, -7), v3(0, 9, -9.5), v3(0, 9, -17.3) }
local at = 1
return function()
    local hero = world:find("hero")
    if hero.pos.y < 8 then error("fell off the bridge at " .. tostring(hero.pos), 0) end
    if store.beacon then pass("beacon lit after " .. math.floor(time.now) .. " s") end
    if dist(flat(hero.pos), flat(way[at])) < 0.4 then
        if at == #way then return { use = math.floor(time.now * 4) % 2 == 0 } end
        at += 1
    end
    local d, ahead = vector.normalize(flat(way[at] - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
