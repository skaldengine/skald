-- scene: start
-- time: 150
-- Bot for `skald test`: walks to the crystals along the paths, fights whatever comes near, and brings them home.
local hero, king = world:find("hero"), world:find("king")
local stage, since, wait_ = 1, 0, 0

-- Where to go, one after another. fight: stay until the king is beaten
local WAY = {
    { 27, 12 },
    { 22, 19 },
    { 16, 18.4 },
    { 10.5, 20.6 },
    { 16, 18.4 },
    { 25, 19 },
    { 32, 19 },
    { 38.5, 19 },
    { 44, 20.4 },
    { 38.5, 19 },
    { 29, 19 },
    { 27.4, 26 },
    { 27.4, 30, fight = true },
    { 27.4, 26 },
    { 27, 19 },
}

on("won", function(e) pass(`circle awake after {math.floor(e.secs)} s with {e.hearts} hearts`) end)
on("scene", function() fail("the hero fell") end)

local function toward(goal)
    local d = goal - hero.pos
    local far = vector.magnitude(d)
    return if far > 0.15 then d / far else v2(0, 0), far
end

return function(dt)
    since += dt
    wait_ -= dt
    if since > 40 then fail(`stuck on the way to point {stage} at {hero.pos.x}, {hero.pos.y}`) end
    -- The nearest slime
    local foe, near = nil, 4
    for _, e in world:all("slime") do
        local far = vector.magnitude(e.pos - hero.pos) - (if e == king then 0.9 else 0)
        if e.dissolve == 0 and far < near then
            foe, near = e, far
        end
    end
    if foe then
        local way = toward(foe.pos)
        if near < 1.35 and wait_ <= 0 then
            wait_ = 0.36
            return { x = way.x, y = way.y, attack = true }
        end
        -- Between two blows a step back, so that it lands in front of him
        local k = if near < 1.2 then -1 elseif near > 1.5 then 1 else 0
        return { x = way.x * k, y = way.y * k }
    end
    local goal = WAY[math.min(stage, #WAY)]
    local point = v2(goal[1], goal[2])
    if goal.fight then
        for _, e in world:all("crystal") do
            if e.pos.y > 24 then point = e.pos end
        end
    end
    local way, far = toward(point)
    if far < 0.5 and not (goal.fight and king.alive) then
        stage, since = stage + 1, 0
    end
    return { x = way.x, y = way.y }
end
