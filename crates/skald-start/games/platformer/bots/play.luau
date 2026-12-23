-- scene: start
-- time: 120
-- Bot for `skald test`: plays the level from the first island to the flag. It runs right, jumps where the ground ends,
-- waits for moving stones and spikes, and fails when it gets stuck.
local hero = world:find("hero")
local score = require("skald/score")
local parts = require("skald/parts")
local far, since, held = -100, 0, 0
local last, target = nil, nil

on("goal", function()
    pass(`goal after {math.floor(time.now)} s, {score.get("coins")} coins, {score.get("falls")} falls`)
end)

local function solid(x, down) return world:ray(v3(x, hero.pos.y + 0.6, 0), v3(0, -1, 0), down or 1.4) ~= nil end
-- Will this fall end on something? Follows the arc for a second, running on or (`slow`) steering back
local function lands(slow)
    local x, y, up, run = hero.pos.x, hero.pos.y, hero.jump, 5.6
    for _ = 1, 20 do
        up -= 28 * 0.05
        run = if slow then math.max(run - slow * 0.05, 0) else run
        x += run * 0.05
        y += up * 0.05
        if up < 0 and world:ray(v3(x, y + 0.6, 0), v3(0, -1, 0), 0.6 - up * 0.05) then return true end
    end
    return false
end
-- Stones that travel: where to wait for them, and when they are near enough
local FERRIES = {
    { name = "ferry", from = 35.6, near = 40.4 },
    { name = "lift", from = 80.6, low = 45.9 },
    { name = "swing1", from = 91.4, near = 96.6 },
}
local function wait_here(x)
    for _, f in FERRIES do
        local e = world:find(f.name)
        if hero.ground == e then
            -- Get off as soon as the far side is close
            if f.name == "ferry" and e.pos.x < 46.2 then return true end
            if f.name == "lift" and e.pos.y < 52.2 then return true end
            if f.name == "swing1" and e.pos.x < 98.2 then return true end
        elseif x > f.from and x < f.from + 1.4 and hero.grounded then
            if f.near and e.pos.x > f.near then return true end
            if f.low and e.pos.y > f.low then return true end
        end
    end
    for _, n in { "spikes1", "spikes2" } do
        local s = parts.of(n, "hurt")
        local d = s.home.x - x
        -- Go when they have just gone in
        if d > 0.9 and d < 1.7 and (s.on or s.t % 2.7 > 1.7) then return true end
    end
    return false
end

-- In the air above a place to wait at: come down on it instead of flying past
local function brakes(x)
    for _, f in FERRIES do
        local e = world:find(f.name)
        local away = if f.near then e.pos.x > f.near else e.pos.y > f.low
        if away and not hero.grounded and x > f.from - 1.4 and x < f.from + 1.4 and solid(x, 6) then
            return clamp((f.from - x) * 2, -1, 1)
        end
    end
    return nil
end

-- On the way to a moving stone: come down in its middle, with the second jump if it is too far
local function steer(e)
    local up, y = hero.jump, hero.pos.y - e.pos.y
    local t = (up + math.sqrt(math.max(up * up + 2 * 25 * math.max(y, 0), 0))) / 25
    local want = (e.pos.x - hero.pos.x) / math.max(t, 0.05)
    return { x = clamp((want - hero.vel.x) / 1.5, -1, 1), jump = up < 0 and (y < 0.3 or want > 7) }
end

return function(dt)
    local x = hero.pos.x
    since += dt
    if x > far + 1 then
        far, since = x, 0
    end
    if x < far - 6 then far = x end
    if since > 16 then fail(`stuck at {hero.pos}`) end
    if hero.pos.y < 38 then return {} end
    if wait_here(x) then return { x = 0 } end
    if hero.grounded then target = nil end
    if target then return steer(target) end
    local brake = brakes(x)
    if brake then return { x = brake } end
    local jump = false
    if hero.grounded then
        held = 0
        jump = not solid(x + 0.75) and not (hero.ground and hero.ground.name ~= "" and solid(x + 0.4, 0.8))
        for _, b in world:all("burr") do
            local d = b.pos.x - x
            if d > 0 and d < 2.0 and math.abs(b.pos.y - hero.pos.y) < 1 then jump = true end
        end
    elseif held > 0 then
        jump = true -- keep it down for the full height
        held -= dt
        if held <= 0 then jump = false end
    elseif hero.jump < -1.0 and not lands() and lands(22) then
        return { x = -1 }
    elseif hero.jump < -2.0 and not lands() then
        jump = true -- the second jump, when the first was not enough
    end
    if jump and held <= 0 then held = 0.3 end
    if jump and hero.grounded then
        for _, f in FERRIES do
            if x > f.from and x < f.from + 1.4 then target = world:find(f.name) end
        end
    end
    if last and not jump then held = 0 end
    last = jump
    return { x = 1, jump = jump }
end
