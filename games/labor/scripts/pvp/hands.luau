-- Hands of a person for the bots of scene pvp: keys and mouse for one step. Goes where its team is needed,
-- aims, shoots, reloads, throws, changes weapon, view and equipment.
local play = require("skald/shooter/play")
-- Nearest enemy the player could hit from where the eye is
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
local function turn(from, to) return (to - from + 180) % 360 - 180 end

local last, lost = nil, 0
return function(g, beat, dt)
    local s, t = g.me.s, time.now
    local c = { x = 0, y = 0 }
    local foe, d = target(g, s)
    local want, up = s.s.yaw, 0
    local wish = g.mode.goal and g.mode.goal(g, g.me)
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
            local p = way and way.points[2] or zone
            want = yaw_to(s.e.pos, p)
            if math.abs(turn(play.yaw, want)) < 40 then c.y, c.sprint = 1, true end
        else
            want = (t * 40) % 360
        end
        c.reload = beat % 200 == 0
        c.leap = beat % 330 < 3
        c.crouch = beat % 500 < 60
    end
    -- Stuck somewhere? Steps aside
    lost = if last and dist(last, s.e.pos) < 0.005 and c.y > 0 then lost + dt else math.max(0, lost - dt)
    if lost > 0.5 then c.x = if beat % 120 < 60 then 1 else -1 end
    last = s.e.pos
    c.look_x = -clamp(turn(play.yaw, want), -9, 9) * 0.5
    c.look_y = -clamp(up - play.pitch, -6, 6) * 0.5
    c.ping, c.view = beat % 900 == 5, beat % 1500 == 700
    c.loadout = beat % 2400 == 1200
    c.weapon_2, c.weapon_1 = beat % 1800 == 900, beat % 1800 == 1100
    return c
end
