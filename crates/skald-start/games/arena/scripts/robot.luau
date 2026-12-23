-- Plays like a person, with keys and mouse: goes where its team is needed, aims, shoots, reloads, changes guns.
-- For the bots in bots/. The bots of a match are something else, they come from the engine: skald docs ai
local match = require("skald/match")

-- The nearest opponent whom `p` can see, and how far away they are
local function target(g, p)
    local best, near = nil, 60
    local eye = p.s:eye()
    for _, q in g.players do
        -- `hidden`: the server does not say where they are, because nobody of this team sees or hears them
        if not q.alive or q.team == p.team or q.e.net.hidden then continue end
        local at = q.e.pos + v3(0, 1.2, 0)
        local way = at - eye
        local d = vector.magnitude(way)
        if d < near and not world:ray(eye, way / d, d - 0.5) then
            best, near = at, d
        end
    end
    return best, near
end

local stuck = {} -- seconds without getting anywhere, for each player
local was = {}

-- The keys of player `p` in frame number `beat`
return function(g, p, beat, dt)
    local s, seat = p.s, p.s.seat
    local c = { x = 0, y = 0 }
    if not p.alive or not seat or seat.held then return c end
    local want, up = s.s.yaw, 0
    local foe, d = target(g, p)
    if foe then
        local eye = s:eye()
        want = yaw_to(eye, foe)
        up = math.deg(math.asin(clamp((foe.y - eye.y) / d, -1, 1)))
        c.fire = math.abs(wrap(want - seat.yaw)) < 3 and beat % 14 < 9
        c.aim = d > 8
        c.x = if beat % 180 < 90 then 0.6 else -0.6
    else
        local goal = g.mode.goal and g.mode.goal(g, p) or match.search(g, p)
        local to = if goal then goal.pos else v3()
        if dist(to, s.e.pos) > 1.5 then
            local way = nav:path(s.e.pos, to)
            want = yaw_to(s.e.pos, way and way.points[2] or to)
            if math.abs(wrap(want - seat.yaw)) < 40 then
                c.y, c.sprint = 1, true
            end
        else
            want = (time.now * 40) % 360
        end
        c.reload = beat % 200 == 0
        c.leap = beat % 330 < 3
    end
    -- At a corner: one step aside
    local stands = c.y > 0 and was[p.key] and dist(was[p.key], s.e.pos) < 0.005
    stuck[p.key] = math.max(0, (stuck[p.key] or 0) + (if stands then dt else -dt))
    if stuck[p.key] > 0.5 then c.x = if beat % 120 < 60 then 1 else -1 end
    was[p.key] = s.e.pos
    c.look_x = -clamp(wrap(want - seat.yaw), -9, 9) * 0.5
    c.look_y = -clamp(up - seat.pitch, -6, 6) * 0.5
    c.weapon_2, c.weapon_3, c.weapon_1 = beat % 1800 == 700, beat % 1800 == 1100, beat % 1800 == 1500
    c.ping = beat % 900 == 5
    return c
end
