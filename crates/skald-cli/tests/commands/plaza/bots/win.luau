-- scene: start
-- time: 60
-- Collects the three coins, goes through the door and to the goal.
local hero = world:find("hero")
local way = { "coin1", "coin2", "coin3", "goal" }
local n = 1
on("goal", function() pass("three coins, the door, the goal") end)
on("died", function(ev) if ev.who == hero then fail("the guard was faster") end end)
on("score", function() n += 1 end)
return function()
    local to = world:find(way[n])
    if not to then return {} end
    local d = flat(to.pos - hero.pos)
    if vector.magnitude(d) < 0.01 then return {} end
    d = vector.normalize(d)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = true }
end
