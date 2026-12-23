-- scene: start
-- time: 150
-- Bot for `skald test`: runs through the whole forest, collects the lights on its way and opens the gate.
local hero, raft = world:find("hero"), world:find("raft")
local stage, since, held = 1, 0, 0
local wall, dash = 1, 0 -- the wall it climbs to next, seconds until it dashes

-- Where to go, one after another. jump: do it when it gets there. up: from wall to wall. ride: wait for the raft
local WAY = {
    { 9, 6 },
    { 15.4, 5, jump = true },
    { 20.8, 6 },
    { 26.5, 7 },
    { 32.6, 7, jump = true },
    { 36.4, 9 },
    { 37.6, 9, jump = true },
    { 40.5, 11 },
    { 41.6, 11, jump = true },
    { 46, 9 },
    { 52.6, 10 },
    { 57, 4, swim = true },
    { 61.5, 3.8, swim = true },
    { 66.5, 5.5, swim = true },
    { 69.2, 7.9, swim = true, jump = true },
    { 71.4, 8, jump = true },
    { 74, 10 },
    { 78, 10 },
    { 80.5, 19, up = true },
    { 85.4, 19, ride = true },
    { 100.6, 17 },
    { 102.6, 17, jump = true, dash = true },
    { 113.5, 14 },
    { 118.5, 14 },
}

on("won", function(e)
    pass(`gate open after {math.floor(e.secs)} s, {e.lights} lights, {e.falls} falls`)
end)

-- Up between two walls: jump off, hold on to the other one, jump again
local function climb(goal)
    if hero.pos.y > goal[2] - 0.1 then return 1 end
    if held < -0.05 and (hero.grounded or hero.wall == wall and hero.vel.y < 1.5) then
        held = 0.22
        if not hero.grounded then wall = -wall end
    end
    return wall
end

-- Onto the raft when it is near, and off it on the other side
local function ride()
    local way = raft.pos.x - hero.pos.x
    if hero.ground == raft then
        if raft.pos.x < 96 then return clamp(way, -1, 1) end
        if hero.pos.x > raft.pos.x + 1 then
            stage, held = stage + 1, 0.4
        end
        return 1
    end
    if hero.grounded and way > 4.2 then return 0 end
    return if math.abs(way) < 0.2 then 0 else math.sign(way)
end

-- A beetle right in front of him: jump
local function beetle(dir)
    for _, e in world:all("beetle") do
        local way = (e.pos.x - hero.pos.x) * dir
        if e.dissolve == 0 and way > 0 and way < 2 and math.abs(e.pos.y - hero.pos.y) < 1 then return true end
    end
    return false
end

local last = hero.pos.x
return function(dt)
    -- Thrown back: begin again at the nearest place before it
    if math.abs(hero.pos.x - last) > 3 then
        stage = 1
        while stage < #WAY and WAY[stage][1] < hero.pos.x + 0.5 do
            stage += 1
        end
        held = if stage > 1 and WAY[stage - 1].jump then 0.4 else 0
    end
    last = hero.pos.x
    since, held, dash = since + dt, held - dt, dash - dt
    local goal = WAY[math.min(stage, #WAY)]
    local dx, dy = goal[1] - hero.pos.x, goal[2] - hero.pos.y
    if since > 20 then fail(`stuck on the way to {goal[1]}, {goal[2]} at {hero.pos.x}, {hero.pos.y}`) end
    local near = math.abs(dx) < 0.45 and (not goal.swim or math.abs(dy) < 0.7)
    if goal.up and hero.grounded and dy < 0.1 then
        stage, since = stage + 1, 0
    elseif near and (hero.grounded or goal.swim) and math.abs(dy) < 1.6 and not goal.ride then
        stage, since = stage + 1, 0
        if goal.jump then held = 0.4 end
        if goal.dash then dash = 0.45 end
        return { x = 1, y = 0, jump = goal.jump }
    end
    local x = if math.abs(dx) < 0.2 then 0 else math.sign(dx)
    if goal.up then
        x = climb(goal)
    elseif goal.ride and (near or hero.ground == raft or dx < 0) then
        x = ride()
    end
    if hero.grounded and held < 0 and beetle(x) then held = 0.3 end
    local now = dash < 0 and dash + dt >= 0
    return { x = x, y = if goal.swim then clamp(dy * 2, -1, 1) else 0, jump = held > 0, dodge = now }
end
