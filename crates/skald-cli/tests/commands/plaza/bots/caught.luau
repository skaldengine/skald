-- scene: start
-- time: 40
-- Stands still where the guard walks, until it is caught.
local hero = world:find("hero")
on("died", function(ev) if ev.who == hero then pass("the guard caught the hero") end end)
return function()
    local d = flat(v3(0, 0, -1) - hero.pos)
    if vector.magnitude(d) < 0.4 then return {} end
    d = vector.normalize(d)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
