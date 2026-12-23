-- scene: hochrechnen
-- time: 60
-- Bot for `skald test`: watches one round of the film, then takes over the hero and leaves the yard through the gate.
-- It fails if a camera does not cut, the hero jumps or gets stuck, the wheel stands still, or the fence lets him pass.
local hero = world:find("hero")
local last, top, taken = hero.pos, 0, 0
local goal = { v3(0.2, 0, 6.6), v3(0.1, 0, 11.6), v3(5.5, 0, 11.4), v3(5.5, 0, 7.4) }
local k = 1

return function(dt)
    local step = dist(hero.pos, last)
    last = hero.pos
    if step > 0.25 then fail(`the hero jumped {step} m in one frame`) end
    if yard.film then
        top = math.max(top, step / math.max(dt, 0.001))
        if time.now < 20 then return {} end
        if yard.cuts ~= 3 then fail(`{yard.cuts} cuts in 20 s, expected 3`) end
        if yard.laps < 4 then fail(`the hero ran only {yard.laps} laps`) end
        if top < 4 then fail(`the hero is too slow: {top} m/s`) end
        if yard.turned < 2000 then fail(`the wheel turned only {yard.turned} degrees`) end
    end
    taken += dt
    if taken > 25 then
        -- The last goal lies behind the fence: whoever stands in front of it did everything right
        if k == 4 and hero.pos.z > 9.2 then
            pass("three cuts, four laps, and the fence holds")
            return {}
        end
        fail(`stuck on the way to point {k} at {hero.pos}`)
    end
    if k < 4 and dist(hero.pos, goal[k]) < 0.35 then k += 1 end
    if k == 4 and hero.pos.z < 8.8 then fail("the hero walked through the fence") end
    local d, ahead = vector.normalize(flat(goal[k] - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
