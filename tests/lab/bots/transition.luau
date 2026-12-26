-- scene: transition
-- time: 150
-- Bot for `skald test`: walks through the seam between two scenes, throws a stone into the pool, comes back with a cut
-- and leaves. Fails when anything jumps at the seam: hero, speed, camera, torch, light or fade.
local passage = require("transition/passage")
local hero = world:find("hero")
-- Bots begin anew in every scene, only `store` comes along
local want = store._bot or { phase = "in", visits = store.transition_visits or 0 }
local hall = world.scene == "transition_cave"
local O = if hall then passage.OFFSET else v3()
local WAY = if hall
    then { v3(2.6, 0, -23), v3(-0.4, 0, -29), v3(-1, 0, -37), v3(-2.6, 0, -40) }
    else { v3(0.3, 0, 8), v3(0, 0, 2), v3(0.2, 0, -5), v3(2.6, 0, -11), v3(4.4, 0, -19) }
local k, tapped, since = 1, 0, 0
if not hall and want.phase == "in" then store.transition_stones = nil end

local function to(p, near)
    local d = flat(p - hero.pos)
    if vector.magnitude(d) < near then return nil end
    d = vector.normalize(d)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = true }
end
local function tap(key)
    tapped += 1
    return if tapped % 20 == 10 then { [key] = true } else {}
end
local function next_phase(name)
    want.phase, since = name, 0
    store._bot = want
end
local function xyz(v) return { v.x, v.y, v.z } end
local function near(what, a, b, most)
    local d = vector.magnitude(v3(a[1], a[2], a[3]) - v3(b[1], b[2], b[3]))
    if d > most then fail(`{what} jumps by {d} at the seam`) end
end

-- What the last frame before the seam looked like
local function remember()
    want.at, want.cam, want.aim = xyz(hero.pos), xyz(cam.pos), xyz(cam.target)
    want.vel, want.yaw, want.fade = xyz(hero.vel), hero.yaw, world.fade
    want.env = { world.env.exposure, world.env.fog, world.env.sun_strength }
    store._bot = want
end
local function compare()
    local s = xyz(O)
    local function moved(p) return { p[1] + s[1], p[2] + s[2], p[3] + s[3] } end
    local a = world.arrival
    if not a or a.from ~= "meadow" then fail("world.arrival does not say where we come from") end
    near("the hero", moved(want.at), xyz(hero.pos), 0.25)
    near("the camera", moved(want.cam), xyz(cam.pos), 0.3)
    near("the target of the camera", moved(want.aim), xyz(cam.target), 0.3)
    near("the speed of the hero", want.vel, xyz(hero.vel), 0.6)
    near("the light", want.env, { world.env.exposure, world.env.fog, world.env.sun_strength }, 0.02)
    if math.abs(wrap(want.yaw - hero.yaw)) > 12 then fail("the hero turns at the seam") end
    if math.abs(want.fade - world.fade) > 0.01 then fail("the picture fades at the seam") end
    local torch = world:find("torch")
    if not torch then return fail("the torch stayed behind") end
    if dist(torch.pos, hero:bone("hand_r")) > 0.3 then fail("the torch is not in the hand any more") end
end

local phases = {}
phases["in"] = function()
    if hall then
        compare()
        next_phase("pool")
        return {}
    end
    if hero.pos.z < 0 then remember() end
    local go_on = to(WAY[k] + O, 0.7)
    if not go_on then k = math.min(k + 1, #WAY) end
    return go_on or {}
end
function phases.pool()
    local go_on = k <= #WAY and to(WAY[k] + O, 0.7)
    if go_on then return go_on end
    if k <= #WAY then
        k, since = k + 1, 0
        return {}
    end
    if store.transition_stones == 1 then
        if math.abs(world.env.exposure - 1.7) > 0.01 then fail("the cave never got its own light") end
        next_phase("heart")
        return {}
    end
    if since > 5 then fail(`no stone fell into the water, the hero is at {hero.pos - O}`) end
    -- Turn towards the water, then throw once
    if since < 0.6 then return to(v3(-3.5, 0, -48.6) + O, 0.1) or {} end
    tapped += 1
    return { use = tapped == 5 }
end
function phases.heart()
    if not hall then
        if world.arrival then fail("a cut must not have on arrival") end
        if store.transition_visits ~= want.visits + 1 then fail("store did not come along") end
        next_phase("out")
        return {}
    end
    return to(world:find("heart").pos, 1.4) or tap("use")
end
function phases.out()
    if since < 2 then return {} end
    if since > 6 then fail("pause does not end the game") end
    if world.fade == 0 then pass("through the seam without a jump, one stone in the pool, back with a cut, and out") end
    return tap("pause")
end

return function(dt)
    since += dt
    return phases[want.phase]()
end
