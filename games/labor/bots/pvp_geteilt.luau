-- scene: pvp
-- time: 300
-- A split screen: a second person joins with a pad while the match runs, both play with devices of their own, and the
-- second one leaves again. Fails if one device moves the other person, if a picture shows the wrong one, if one of them
-- cannot fight or come back, or if the first one is not alone again afterwards.
local match = require("skald/match")
local online = require("skald/match/online")
local hands = require("pvp/hands")
local PLAY = 150 -- seconds both play

local seen, came = {}, {}
local function count(p, k) seen[p.key][k] = (seen[p.key][k] or 0) + 1 end
local function mine(s)
    local p = s and s.p
    return if p and seen[p.key] then p else nil
end
on("fire", function(ev)
    if mine(ev.s) then count(ev.s.p, "shots") end
end)
on("hurt", function(ev)
    if mine(ev.by) and ev.by ~= ev.s then count(ev.by.p, "hits") end
end)
on("match:kill", function(ev)
    if seen[ev.p.key] then count(ev.p, "deaths") end
end)
on("match:spawn", function(ev)
    came[ev.p.key] = time.now
    if seen[ev.p.key] and (seen[ev.p.key].deaths or 0) > 0 then count(ev.p, "returns") end
end)

local beat, step, since = 0, "alone", nil
local second, from
local function to(what) step, since, from = what, time.now, nil end

-- What both do: `one` with keys and mouse, `two` with the pad. Whoever plays alone uses everything
local function both(one, two)
    local out = table.clone(one)
    out.keys, out.pad1 = one, two
    return out
end
-- Whoever has just come back gets their view with the next step
local function ready(p) return p.alive and not p.s.seat.held and time.now - (came[p.key] or -9) > 0.3 end
local function act(g, p, k, dt) return if ready(p) then hands(g, beat + k, dt, p) else {} end

-- Every picture belongs to whom it shows
local function pictures(g)
    if #g.locals ~= 2 or cam.views ~= 2 then fail(`{#g.locals} people and {cam.views} pictures, not 2`) end
    for i, p in g.locals do
        if p.s.seat.pane ~= i then fail(`{p.name} looks at picture {p.s.seat.pane}, not {i}`) end
        if not ready(p) or p.eyes and p.eyes.busy then continue end
        local away = vector.magnitude(cam:view(i).pos - p.s:eye())
        if away > 5 then fail(`the camera of {p.name} is {away} m away from them`) end
        if not p.hud then fail(`{p.name} has no display`) end
    end
    if g.locals[1].hud == g.locals[2].hud then fail("both have the same display") end
end
-- One turns, the other one's view has to stay where it is
local function apart(g, who)
    local a, b = g.locals[who], g.locals[3 - who]
    if not ready(a) or not ready(b) then
        from = nil
        return {}
    end
    from = from or { t = time.now, a = a.s.seat.yaw, b = b.s.seat.yaw }
    if time.now - from.t > 0.5 then
        local turned, other = math.abs(wrap(a.s.seat.yaw - from.a)), math.abs(wrap(b.s.seat.yaw - from.b))
        if turned < 5 then fail(`the device of {a.name} turned the view only {turned} degrees`) end
        if other > 0.01 then fail(`the device of {a.name} turned the view of {b.name} by {other} degrees`) end
        to(if who == 1 then "apart 2" else "play")
        return {}
    end
    local turn, rest = { look_x = 2 }, {}
    return if who == 1 then both(turn, rest) else both(rest, turn)
end
local function check(g)
    for _, p in g.locals do
        for _, k in { "shots", "hits", "deaths", "returns" } do
            if not seen[p.key][k] then fail(`{p.name} played {PLAY} s without {k}`) end
        end
    end
end

return function(dt)
    local g = match.now
    if not g or not g.me then return {} end
    beat += 1
    since = since or time.now
    if step == "alone" then
        if g.phase ~= "live" then return {} end
        if g.me.s.seat.input ~= input then fail("whoever is alone does not play with every device") end
        to("join")
    end
    if step == "join" then
        second = g.locals[2]
        if second then
            seen[g.me.key], seen[second.key] = {}, {}
            if second.team ~= g.me.team then fail("the second person is not in the team of the first one") end
            to("apart 1")
            return {}
        end
        if time.now - since > 2 then fail("nobody joined with the pad") end
        return both({}, { join = true })
    end
    if step == "leave" then
        if #g.locals == 1 then
            if cam.views ~= 1 then fail(`one person, but {cam.views} pictures`) end
            if table.find(g.players, second) then fail("whoever left still plays") end
            to("alone again")
            return {}
        end
        if time.now - since > 2 then fail("the second person could not leave") end
        return both({}, { join = true })
    end
    if step == "alone again" then
        if not ready(g.me) then
            from = nil
            return {}
        end
        from = from or { t = time.now, a = g.me.s.seat.yaw }
        if time.now - from.t < 0.5 then return { look_x = 2 } end
        if math.abs(wrap(g.me.s.seat.yaw - from.a)) < 5 then fail("the first person cannot look around any more") end
        local a = seen[g.me.key]
        local b = seen[second.key]
        pass(`two at one screen: {a.shots} and {b.shots} shots, {a.hits} and {b.hits} hits, `
            .. `{a.deaths} and {b.deaths} deaths`)
        return {}
    end

    if beat % 20 == 0 then pictures(g) end
    if step == "apart 1" then return apart(g, 1) end
    if step == "apart 2" then return apart(g, 2) end
    -- A match that ends early goes on with the next one
    if time.now - since > PLAY and g.phase == "live" then
        check(g)
        to("leave")
        return {}
    end
    return both(act(g, g.locals[1], 0, dt), act(g, g.locals[2], 457, dt))
end
