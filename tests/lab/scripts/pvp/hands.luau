-- Hands of a person for the bots of scene pvp: keys and mouse for one step. Goes where its team is needed,
-- aims, shoots, reloads, throws, changes weapon, view and equipment. `p` is whose hands they are, by default the first
-- one at the screen. `to`: where to go instead, { pos, use, exact }.
-- Nearest enemy the player could hit from where the eye is
local function target(g, me)
    local best, near
    local s = me.s
    for _, p in g.players do
        -- Without teams everybody has the same empty one
        if p == me or not p.alive or p.team == me.team and p.team ~= "" or not p.e.visible then continue end
        local to = p.e.pos + v3(0, 1.2, 0)
        local way = to - s:eye()
        local d = vector.magnitude(way)
        if (not near or d < near) and not world:ray(s:eye(), way / d, d - 0.5) then
            best, near = to, d
        end
    end
    return best, near
end
local function turn(from, to) return (to - from + 180) % 360 - 180 end

local mind = {}
return function(g, beat, dt, p, to)
    p = p or g.me
    local s, t, play = p.s, time.now, p.s.seat
    local m = mind[p.key] or { lost = 0 }
    mind[p.key] = m
    local c = { x = 0, y = 0 }
    local foe, d = target(g, p)
    local want, up = s.s.yaw, 0
    -- Where the mode has no place to go to: loot, the circle, or the others
    local wish = to or (if g.mode.goal then g.mode.goal(g, p) else require("skald/match").goal({ s = s }))
    -- With the charge or a flag there is no time for a fight, only while waiting at home
    if foe and not (s.carries and wish and not wish.hold) then
        want = yaw_to(s:eye(), foe)
        up = math.deg(math.asin(clamp((foe.y - s:eye().y) / d, -1, 1)))
        c.fire = math.abs(turn(play.yaw, want)) < 3 and beat % 14 < 9
        c.aim = d > 8
        c.ability_1 = d > 8 and d < 20 and beat % 400 < 5
    else
        local zone = wish and wish.pos or v3()
        c.use = wish and wish.use and dist(zone, s.e.pos) < 1.4
        if dist(zone, s.e.pos) > (wish and wish.exact and 0.5 or wish and wish.use and 1.2 or 2) then
            local way = nav:path(s.e.pos, zone)
            want = yaw_to(s.e.pos, way and way.points[2] or zone)
            if math.abs(turn(play.yaw, want)) < 40 then c.y, c.sprint = 1, true end
        else
            want = (t * 40) % 360
        end
        c.reload = beat % 200 == 0
        c.leap = beat % 330 < 3
        c.crouch = beat % 500 < 60
    end
    -- Stuck somewhere? Steps aside
    local stands = m.last and dist(m.last, s.e.pos) < 0.005 and c.y > 0
    m.lost = if stands then m.lost + dt else math.max(0, m.lost - dt)
    if m.lost > 0.5 then c.x = if beat % 120 < 60 then 1 else -1 end
    m.last = s.e.pos
    c.look_x = -clamp(turn(play.yaw, want), -9, 9) * 0.5
    c.look_y = -clamp(up - play.pitch, -6, 6) * 0.5
    c.ping, c.view = beat % 900 == 5, beat % 1500 == 700
    c.loadout = beat % 2400 == 1200
    c.weapon_2, c.weapon_1 = beat % 1800 == 900, beat % 1800 == 1100
    return c
end
