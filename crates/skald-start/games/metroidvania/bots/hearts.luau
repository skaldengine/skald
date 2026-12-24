-- scene: start
-- time: 120
-- Bot for `skald test`: can do everything from the start and fetches the hearts beside the main way: one across the
-- lake, which takes diving and a dash through the veil, and one under the roof.
local wanderer = require("wanderer")
local hero = wanderer.who
local stage, since, held, rest, beat = 0, 0, 0, 0, 0

-- put: he is put here. down: let himself fall. swim, dash as they say
local WAY = {
    { 16, 32, put = true },
    { 13, 16, down = true },
    { 24.5, 16 },
    { 32, 13.4, swim = true },
    { 41, 13.4, swim = true },
    { 49, 14.6, swim = true },
    { 53.4, 16 },
    { 58, 14 },
    { 64, 14, dash = true },
    { 27, 40, put = true },
    { 20, 44 },
    { 16, 44 },
    { 10, 42 },
    { 4.6, 41 },
}

local function jump()
    if held <= 0 and rest <= 0 then
        held, rest = 0.42, 0.48
    end
end
return function(dt)
    beat += 1
    if not store.playing then return { menu_ok = beat % 20 == 0 } end
    if stage == 0 then
        store.run.relics = { claws = true, wings = true, dash = true }
        wanderer.learn()
        stage = 1
    end
    since, held, rest = since + dt, held - dt, rest - dt
    local goal = WAY[stage]
    if not goal then
        if store.run.hearts ~= 2 then fail(`{store.run.hearts} hearts instead of 2`) end
        return pass(`both hearts, {wanderer.hearts} of {wanderer.most()} left`)
    end
    if since > 20 then fail(`stuck on the way to {goal[1]}, {goal[2]} at {hero.pos.x}, {hero.pos.y}`) end
    if goal.put then
        wanderer.place(v2(goal[1], goal[2]))
        stage, since = stage + 1, 0
        return {}
    end
    local dx, dy = goal[1] - hero.pos.x, goal[2] - hero.pos.y
    if math.abs(dx) < 0.5 and math.abs(dy) < 0.5 and (goal.swim or hero.grounded) then
        stage, since = stage + 1, 0
        return {}
    end
    local x = if math.abs(dx) < 0.15 then 0 else math.sign(dx)
    if hero.water > 0.3 then
        -- Out of the water with the jump key, close below its surface
        if not goal.swim and hero.water < 0.95 then jump() end
        return { x = x, y = clamp(dy * 2, -1, 1), jump = held > 0 }
    end
    if not goal.down and hero.grounded then
        local ahead = world:ray(hero.pos + v2(x * 0.7, 0.3), v2(0, -1), 1.0)
        if hero.wall == x or dy > 0.6 and math.abs(dx) < 3 or not ahead and dy > -0.5 then jump() end
    elseif dy > 0.2 and hero.vel.y < 1 and wanderer.hero.left > 0 then
        jump()
    end
    local dash = goal.dash and dx < 5.6 and beat % 30 == 0
    return { x = x, y = 0, jump = held > 0, dodge = dash, attack = beat % 25 == 0 }
end
