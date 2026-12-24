-- scene: start
-- time: 420
-- Bot for `skald test`: begins a new game, finds the three relics, rests at every statue on its way, loads the saved
-- game before the last hall, beats the warden and leaves through the gate.
local save = require("skald/save")
local wanderer = require("wanderer")
local things = require("things")
local warden = require("warden")
local hero = wanderer.who
local stage, since, held, wait_jump, beat = 1, 0, 0, 0, 0
local wall, falls = 1, 0

-- Where to go, one after another. rest: at a statue. down: let himself fall. up: from wall to wall, then leave to
-- `side`; below `low` he goes back to the first step. dash: through the veil
local WAY = {
    { 34.4, 26, rest = true },
    { 86, 26 },
    { 90.4, 14, down = true },
    { 74.5, 14, rest = true },
    { 68.6, 15 },
    { 84.4, 14 },
    { 86, 16 },
    { 89, 18 },
    { 91.6, 20 },
    { 89, 22 },
    { 86, 40, up = true, side = -1, low = 15.5, back = 4, mid = 91 },
    { 82.6, 40, rest = true },
    { 35.6, 41 },
    { 30.5, 26, down = true },
    { 28, 30 },
    { 23.6, 32 },
    { 16, 32 },
    { 11, 2, down = true },
    { 28.6, 4 },
    { 32.6, 2, rest = true, load = true },
    { 36.9, 2 },
    { 43, 2, dash = true },
    { 47, 2 },
    { 74, 2, fight = true },
    { 90.5, 2 },
}

on("won", function(e)
    if e.percent < 60 then fail(`only {e.percent} percent after all relics and the warden`) end
    pass(`out after {math.floor(e.secs)} s, {e.percent} percent, {e.falls} falls`)
end)

local function foe_ahead(dir)
    for _, e in world:all("foe") do
        local way = e.pos - hero.pos
        if e.visible and e.dissolve == 0 and way.x * dir > -0.4 and way.x * dir < 2.4 and math.abs(way.y) < 1.7 then
            return true
        end
    end
    return false
end
-- A button that is let go again before it is pressed once more
local function press_jump(secs)
    if held <= 0 and wait_jump <= 0 then
        held, wait_jump = secs or 0.42, (secs or 0.42) + 0.06
    end
end

local function climb(goal)
    if hero.pos.y > goal[2] - 0.05 then return goal.side end
    if hero.grounded then
        wall = if hero.pos.x < goal.mid then 1 else -1
        if math.abs(goal.mid - hero.pos.x) > 2.3 then return wall end -- out of a doorway first
    end
    if hero.grounded or hero.wall == wall and hero.vel.y < 1.5 then
        if held <= 0 and wait_jump <= 0 then
            press_jump()
            if not hero.grounded then
                -- Still towards the wall while he jumps, and only then to the other one
                wall = -wall
                return -wall
            end
        end
    end
    return wall
end
local function walk(goal)
    local dx, dy = goal[1] - hero.pos.x, goal[2] - hero.pos.y
    local x = if math.abs(dx) < 0.15 then 0 else math.sign(dx)
    if goal.down then return x end
    if hero.grounded then
        local ahead = world:ray(hero.pos + v2(x * 0.7, 0.3), v2(0, -1), 1.0)
        if x ~= 0 and (hero.wall == x or not ahead and dy > -0.5) then press_jump() end
        if dy > 0.6 and math.abs(dx) < 2.6 then press_jump() end
    elseif dy > 0.2 and hero.vel.y < 1 and wanderer.hero.left > 0 then
        press_jump()
    end
    return x
end

-- Strike when he is near, away from his fists, over his waves
local function fight()
    local e = world:all("warden")[1]
    local dx = e.pos.x - hero.pos.x
    local dir, far = math.sign(dx), math.abs(dx)
    for _, w in world:all("wave") do
        local way = w.pos.x - hero.pos.x
        if math.abs(way) < 2.4 and hero.grounded then press_jump() end
    end
    local out = { x = 0, attack = false }
    if e.clip == "raise" or e.clip == "jump" then
        -- Away, or past him where there is no room left
        local free = if dir > 0 then hero.pos.x - 44 else 76 - hero.pos.x
        out.x = if free > 1.5 then -dir else dir
        if free <= 1.5 and hero.grounded then press_jump() end
        out.dodge = far < 3.6 and beat % 40 == 0
    elseif far > 3.1 then
        out.x = dir
    elseif far < 2.3 then
        out.x = -dir
    else
        if wanderer.hero.face ~= dir then out.x = dir end
        out.attack = beat % 6 == 0
    end
    return out
end

local function title()
    if store.playing then return nil end
    if time.now > 30 then fail("the game does not begin") end
    return { menu_ok = beat % 20 == 0 }
end
-- After a defeat or a loaded game: on from the statue where he wakes
local function find_way()
    local best = math.huge
    for i, w in WAY do
        local far = vector.magnitude(v2(w[1], w[2]) - hero.pos)
        if w.rest and far < best then
            stage, best = i, far
        end
    end
    since = 0
end
local ready = false

return function(dt)
    beat += 1
    local menu = title()
    if menu then return menu end
    if not ready or falls ~= store.run.falls and wanderer.state == "play" then
        ready, falls = true, store.run.falls
        find_way()
    end
    local way = WAY[stage]
    if way and way.up and hero.pos.y < way.low then stage -= way.back end
    since, held, wait_jump = since + dt, held - dt, wait_jump - dt
    local goal = WAY[math.min(stage, #WAY)]
    if since > 60 then fail(`stuck on the way to {goal[1]}, {goal[2]} at {hero.pos.x}, {hero.pos.y}`) end
    local dx, dy = goal[1] - hero.pos.x, goal[2] - hero.pos.y
    if goal.fight and store.run.boss then stage, since = stage + 1, 0 end
    local there = math.abs(dx) < 0.5 and math.abs(dy) < 0.4 and hero.grounded
    if there and not goal.fight then
        if goal.rest and not goal.done then
            if beat % 20 == 0 then goal.done = things.near ~= nil end
            return { use = beat % 20 == 0 }
        end
        if goal.load and not store._bot then
            store._bot = "loaded" -- is in the file too, so this happens once
            save.write("run")
            save.load("run")
            return {}
        end
        stage, since = stage + 1, 0
        return {}
    end
    if goal.fight then
        local want = fight()
        want.y, want.jump = 0, held > 0
        return want
    end
    local x = if goal.up then climb(goal) else walk(goal)
    return {
        x = x, y = 0, jump = held > 0,
        dodge = goal.dash and hero.pos.x > 38 and beat % 30 == 0,
        attack = beat % 8 == 0 and foe_ahead(if x == 0 then wanderer.hero.face else x),
    }
end
