-- scene: pvp_village
-- time: 640
-- The large map: gets into the car of its team, drives along the road to the first place, gets out and fights there
-- with keys and mouse like a person. Fails if the car or the places do not do what they should, or if somebody falls
-- through the ground or leaves the map. The bots have to use a car too: one drives at least 40 m, another rides along.
local match = require("skald/match")
local shooter = require("skald/shooter")
local ride = require("skald/shooter/ride")
local play = require("skald/shooter/play")
local hands = require("pvp/hands")
local seen, taken = {}, {}
local function count(k) seen[k] = (seen[k] or 0) + 1 end

on("match:zone", function(ev)
    if ev.what == "taken" then taken[ev.zone] = (taken[ev.zone] or 0) + 1 end
end)
on("match:kill", function(ev)
    count("kills")
    if ev.by and ev.by.s.ride then count("kills from a car") end
end)
local began = {}
on("ride", function(ev)
    local s = ev.s
    if not s.p or not s.p.bot then
        count(if ev.on then "got in" else "got out")
    elseif ev.on then
        began[s] = ev.ride.e.pos
    elseif began[s] then
        local far = dist(began[s], ev.ride.e.pos)
        if far > 40 then count(if ride.drives(s) then "bot drove" else "bot rode along") end
        began[s] = nil
    end
end)
on("ride_wreck", function() count("wrecks") end)

-- Does what `ride.near` allows and waits for it
local beat, step, since, from = 0, "walk", nil, nil
local function to(what)
    step, since = what, time.now
end
local function press(c)
    c.use = beat % 30 == 0
    return c
end

-- Bots take the car too, and leave it wherever they get out: only from the road does this bot find the way
local function on_road(car)
    local _, side = world:spline("pass"):nearest(car.pos)
    return math.abs(side) < 5
end
local function walk(s, car)
    if s.ride then
        from = car.pos
        to("drive")
        return {}
    end
    if ride.near(s) then return press({}) end
    local want = yaw_to(s.e.pos, car.pos)
    local off = wrap(want - play.yaw)
    return { y = if math.abs(off) < 40 then 1 else 0, sprint = true, look_x = -clamp(off, -9, 9) * 0.5 }
end
local function drive(g, s, car)
    if not s.ride then
        fail("the driver lost the car on the way")
        return {}
    end
    if s.e.seated < 1 then return {} end
    local road = world:spline("pass")
    local at, side = road:nearest(car.pos)
    local goal = road:nearest(g.cfg.zone[1].pos)
    if math.abs(side) > 6 then fail(`the car is {side} m beside the middle of the road at {car.pos}`) end
    if math.abs(goal - at) < 16 then
        if math.abs(car.car.speed) > 1.5 then return { leap = true } end
        if dist(from, car.pos) < 60 then fail(`the car came only {dist(from, car.pos)} m far`) end
        to("out")
        return {}
    end
    local ahead = road:at(at + math.sign(goal - at) * 13)
    local a = wrap(yaw_to(car.pos, ahead.pos) - car.yaw)
    return { x = clamp(-a / 18, -1, 1), y = if car.car.speed < 13 then 1 else 0 }
end
local function out(s)
    if s.ride then return press({}) end
    local high = s.e.pos.y - world:ground(s.e.pos.x, s.e.pos.z)
    if high < -0.3 or high > 1.5 then fail(`after getting out the player stands {high} m above the ground`) end
    seen.drove = true
    to("fight")
    return {}
end

-- What the bots at the wheel do: turning the car is counted, standing somewhere with the engine on for long is not
-- allowed, because whoever is stuck has to get out
local stands = {}
local function wheels()
    for _, s in shooter.list do
        local c = s.course
        if not c or not s.ride then
            stands[s] = nil
            continue
        end
        if c.turning then count("beats of turning") end
        local slow = math.abs(s.ride.car.speed) < 0.3
        stands[s] = if slow then (stands[s] or time.now) else nil
        if slow and time.now - stands[s] > 25 then
            fail(`{s.name} has been standing at the wheel for 25 s at {s.e.pos}: {s.bot and s.bot.why}`)
        end
    end
end

-- Nobody falls through the landscape, and bots stay on their map
local function everybody(g)
    for _, p in g.players do
        if not p.alive or p.s.ride then continue end
        local pos = p.e.pos
        if pos.y < world:ground(pos.x, pos.z) - 0.6 then fail(`{p.name} is below the ground at {pos}`) end
        if p.bot and (pos.x < -430 or pos.x > -226 or pos.z < 118 or pos.z > 372) then
            fail(`{p.name} left the map at {pos}`)
        end
    end
end
local function check(g)
    for _, k in { "drove", "got in", "got out", "kills", "bot drove", "bot rode along" } do
        if not seen[k] then fail(`a whole match without: {k}`) end
    end
    local n, all = 0, 0
    for _, times in taken do
        n += 1
        all += times
    end
    if n < 3 then fail(`only {n} of 3 places were taken`) end
    pass(`{g.score.amber}:{g.score.teal}, places taken {all} times, {seen.kills} kills, {seen.wrecks or 0} wrecks, `
        .. `bots drove {seen["bot drove"]} times, {seen["kills from a car"] or 0} kills from a car, `
        .. `{seen["beats of turning"] or 0} times seen turning`)
end

return function(dt)
    local g = match.now
    if not g or not g.me then return {} end
    beat += 1
    if beat % 30 == 1 then
        everybody(g)
        wheels()
    end
    if g.phase == "over" then
        check(g)
        return {}
    end
    if g.phase ~= "live" then return {} end
    local s = g.me.s
    since = since or time.now
    if step ~= "fight" and time.now - since > 45 then fail(`stuck for 45 s at: {step}`) end
    if not g.me.alive or play.held then
        if step ~= "fight" then to("walk") end
        return {}
    end
    local car = world:find("car_amber")
    if step == "walk" and (dist(s.e.pos, car.pos) > 40 or not on_road(car)) then
        -- Back somewhere else, or somebody was faster: fights on foot until the car is there again
        to("fight")
    end
    if step == "fight" and not seen.drove and on_road(car) and ride.near(s) then to("walk") end
    if step == "walk" then return walk(s, car) end
    if step == "drive" then return drive(g, s, car) end
    if step == "out" then return out(s) end
    return hands(g, beat, dt)
end
