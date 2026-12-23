-- scene: start
-- time: 420
-- Gets ready in the waiting room and plays the first match with keys and mouse like a person, until it is over, the
-- best are named and everybody is back in the waiting room.
local match = require("skald/match")
local seen, beat, last, lost = {}, 0, nil, 0
local function count(k) seen[k] = (seen[k] or 0) + 1 end
on("fire", function() count("shots") end)
on("hurt", function() count("hits") end)
on("match:kill", function() count("kills") end)
on("match:zone", function(ev) count(ev.what) end)
on("match:win", function(ev)
    if ev.over then count("wins") end
end)

local function turn(from, to) return (to - from + 180) % 360 - 180 end
-- The nearest enemy one could hit from here
local function target(g, s)
    local best, near
    for _, p in g.players do
        if not p.alive or p.team == g.me.team then continue end
        local to = p.e.pos + v3(0, 1.2, 0)
        local way = to - s:eye()
        local d = vector.magnitude(way)
        if (not near or d < near) and not world:ray(s:eye(), way / d, d - 0.5) then
            best, near = to, d
        end
    end
    return best, near
end
return function(dt)
    local g = match.now
    if not g or not g.me then return {} end
    beat += 1
    if g.phase == "lobby" then
        if seen.wins then
            for _, k in { "shots", "hits", "kills", "taken" } do
                if not seen[k] then fail(`a whole match without {k}`) end
            end
            pass(`{seen.kills} kills, {seen.hits} hits, the zone was taken {seen.taken} times`)
            return {}
        end
        return { menu_ok = beat % 60 >= 30 and beat % 60 < 33 and not g.s.lobby.ready[g.me.key] }
    end
    if g.phase == "over" and not g.s.honours then fail("the match is over and nobody gets an honour") end
    local s = g.me.s
    local eye = s.seat
    if not g.me.alive or not eye then return {} end
    if s.e.pos.y < -2 then fail("the player fell out of the yard") end
    local c = { x = 0, y = 0 }
    local want, up = s.s.yaw, 0
    local foe, d = target(g, s)
    if foe then
        want = yaw_to(s:eye(), foe)
        up = math.deg(math.asin(clamp((foe.y - s:eye().y) / d, -1, 1)))
        c.fire, c.aim = math.abs(turn(eye.yaw, want)) < 3 and beat % 14 < 9, d > 8
        c.ability_1 = d > 8 and d < 20 and beat % 400 < 5
    else
        local wish = g.mode.goal and g.mode.goal(g, g.me)
        local to = wish and wish.pos or v3()
        if dist(to, s.e.pos) > 2 then
            local way = nav:path(s.e.pos, to)
            want = yaw_to(s.e.pos, way and way.points[2] or to)
            if math.abs(turn(eye.yaw, want)) < 40 then
                c.y, c.sprint = 1, true
            end
        else
            want = (time.now * 40) % 360
        end
        c.reload = beat % 200 == 0
    end
    -- Stuck somewhere? A few steps aside
    lost = if last and c.y > 0 and dist(last, s.e.pos) < 0.005 then lost + dt else math.max(0, lost - dt)
    if lost > 0.5 then c.x = if beat % 120 < 60 then 1 else -1 end
    last = s.e.pos
    c.look_x = -clamp(turn(eye.yaw, want), -9, 9) * 0.5
    c.look_y = -clamp(up - eye.pitch, -6, 6) * 0.5
    return c
end
