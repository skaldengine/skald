-- scene: pvp
-- time: 420
-- Plays a match with keys and mouse like a person: goes for the middle, aims, shoots, reloads, throws, changes weapon,
-- view and equipment. Fails if guns, zone, deaths, replay or the table of kills do not do what they should.
local shooter = require("skald/shooter")
local match = require("skald/match")
local play = require("skald/shooter/play")
local seen, names = {}, {}
local function count(k, n) seen[k] = (seen[k] or 0) + (n or 1) end

on("fire", function(ev)
    count("shots")
    if ev.s == match.now.me.s then count("my shots") end
    names[ev.weapon.name or ev.weapon] = true
end)
on("hurt", function() count("hits") end)
on("reload", function() count("reloads") end)
on("blast", function() count("blasts") end)
on("match:kill", function(ev) count(if ev.by and ev.by ~= ev.p then "kills" else "accidents") end)
on("match:zone", function(ev) count(ev.what) end)
on("match:ping", function() count("pings") end)
on("match:win", function() count("wins") end)
on("match:phase", function(ev) count(ev.phase) end)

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

local beat, last, lost = 0, nil, 0
return function(dt)
    local g = match.now
    if not g or not g.me then return {} end
    local s, t = g.me.s, time.now
    beat += 1
    if tape.time then count("replayed") end
    if s.e.pos.y < -3 then fail("the player fell out of the hall") end
    for _, p in g.players do
        if p.e.pos.y < -3 or math.abs(p.e.pos.x) > 23 then fail(`{p.name} left the hall at {p.e.pos}`) end
    end
    if g.phase == "over" and not seen.done then
        seen.done = true
        for _, k in { "shots", "my shots", "hits", "reloads", "blasts", "kills", "taken", "pings", "replayed" } do
            if not seen[k] then fail(`a whole match without {k}`) end
        end
        local kills, deaths, all = 0, 0, {}
        for _, p in g.players do
            kills += p.kills
            deaths += p.deaths
        end
        for n in names do table.insert(all, n) end
        table.sort(all)
        if kills > deaths then fail(`{kills} kills but only {deaths} deaths`) end
        seen.told = `{g.score.amber}:{g.score.teal} after {math.floor(t)} s, {kills} kills, `
            .. `{seen["my shots"]} of {seen.shots} shots by the player, weapons: {table.concat(all, ", ")}`
    end
    -- The match begins again by itself
    if seen.done and g.phase == "warmup" then pass(seen.told) end
    if not g.me.alive or play.held then return {} end

    local c = { x = 0, y = 0 }
    local foe, d = target(g, s)
    local want, up = s.s.yaw, 0
    if foe then
        want = yaw_to(s:eye(), foe)
        up = math.deg(math.asin(clamp((foe.y - s:eye().y) / d, -1, 1)))
        c.fire = math.abs(turn(play.yaw, want)) < 3 and beat % 14 < 9
        c.aim = d > 8
        c.ability_1 = d > 8 and d < 20 and beat % 400 < 5
    else
        local zone = g.cfg.zone[1].pos
        if dist(zone, s.e.pos) > 2.5 then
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
