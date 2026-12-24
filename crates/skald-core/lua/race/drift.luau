-- Driften nach Punkten: Winkel mal Tempo mal Kette. Wer abkommt oder anstößt, verliert, was noch nicht sicher war.
--   local drift = require("skald/race/drift")
--   drift.watch(player)
--   function draw() drift.hud(player) end
local D = {}
local OPTIONS = {
    -- Grad, ab denen es zählt, und ab denen es sich nicht weiter lohnt
    from = 12, best = 48,
    -- m/s, unter denen nichts zählt, und Sekunden, in denen die nächste Kurve die Kette fortsetzt
    slow = 9, hold = 1.3,
    -- Punkte je Sekunde bei 30 m/s und bestem Winkel
    worth = 300,
    -- Strecken entlang der Bahn, in denen es zählt: { { from, to, title, stars = { 3000, 6000, 9000 } } }
    zones = false,
}
local all, order = {}, {}

function D.watch(e, o)
    local s = { total = 0, now = 0, chain = 1, best = 0, rest = 0, secs = 0, rules = table.clone(OPTIONS), zones = {} }
    for k, v in o or {} do
        if OPTIONS[k] == nil then error(`drift.watch has no option '{k}', see racing-game.md`, 2) end
        s.rules[k] = v
    end
    for i, z in s.rules.zones or {} do
        if not (z.from and z.to) then error(`drift.watch: zone {i} needs from and to, metres along the road`, 2) end
        s.zones[i] = { title = z.title or `Zone {i}`, from = z.from, to = z.to, stars = z.stars or {}, points = 0 }
    end
    if not all[e] then table.insert(order, e) end
    all[e] = s
    return s
end
function D.stop(e)
    all[e] = nil
    local i = table.find(order, e)
    if i then table.remove(order, i) end
end
-- { total, now, chain, best, angle, zones, zone }: `now` ist noch nicht sicher
function D.see(e) return all[e] end
function D.reset(e)
    local s = all[e]
    if s then s.total, s.now, s.chain, s.rest, s.secs, s.zone = 0, 0, 1, 0, 0, nil end
end

local function finish(e, s, kept)
    local points = math.floor(s.now * s.chain + 0.5)
    if points > 0 then
        if kept then
            s.total += points
            s.best = math.max(s.best, points)
            if s.zone then s.zone.run += points end
        end
        s.last = { points = points, kept = kept, at = time.now }
        emit("drift", { who = e, points = points, chain = s.chain, seconds = s.secs, kept = kept })
    end
    s.now, s.chain, s.rest, s.secs, s.side = 0, 1, 0, 0, nil
end
-- In welchem Abschnitt der Strecke, auch über die Startlinie hinweg
local function zone_at(s, along)
    for _, z in s.zones do
        local inside = if z.from <= z.to then along >= z.from and along <= z.to else along >= z.from or along <= z.to
        if inside then return z end
    end
    return nil
end
local function zoned(e, s, c)
    local z = c.across and zone_at(s, c.along)
    if z == s.zone then return end
    if s.zone then
        finish(e, s, true)
        local old = s.zone
        local stars = 0
        for _, n in old.stars do
            if old.run >= n then stars += 1 end
        end
        old.points, old.got = math.max(old.points, old.run), math.max(old.got or 0, stars)
        s.shown = { title = old.title, points = old.run, stars = stars, of = #old.stars, at = time.now }
        emit("drift_zone", { who = e, title = old.title, points = old.run, stars = stars })
    end
    s.zone = z
    if z then z.run = 0 end
end

on_tick(function(dt)
    for i = #order, 1, -1 do
        local e = order[i]
        if not e.alive then
            D.stop(e)
            continue
        end
        local s, c = all[e], e.car
        local r = s.rules
        if #s.zones > 0 then zoned(e, s, c) end
        local angle = math.abs(c.angle)
        s.angle = angle
        -- Auf dem Dach, in der Luft, rückwärts: kein Drift
        local slides = angle >= r.from and angle < 100 and vector.magnitude(c.vel) > r.slow and c.airborne < 0.3
        local counts = slides and not c.off_track and (#s.zones == 0 or s.zone ~= nil)
        if slides and c.off_track and s.now > 0 then
            finish(e, s, false)
        elseif counts then
            local side = c.angle > 0
            -- Von einer Seite auf die andere, ohne dazwischen aufzuhören: Die Kette wächst
            if s.side ~= nil and s.side ~= side then s.chain = math.min(s.chain + 0.5, 5) end
            local good = clamp((angle - r.from) / (r.best - r.from), 0, 1)
            s.now += r.worth * (0.25 + 0.75 * good) * vector.magnitude(c.vel) / 30 * dt
            s.side, s.rest = side, r.hold
            s.secs += dt
        elseif s.now > 0 then
            s.rest -= dt
            if s.rest <= 0 then finish(e, s, true) end
        end
    end
end)
on("crash", function(e)
    local s = all[e.who]
    if s and s.now > 0 and e.speed > 3 and e.who.alive then finish(e.who, s, false) end
end)

local WHITE, GOLD, RED = { 1, 1, 1, 0.95 }, { 1, 0.78, 0.25, 1 }, { 1, 0.3, 0.2, 1 }
-- o: { pane } auf einem geteilten Bildschirm
function D.hud(e, o)
    local s = all[e]
    if not s or not e.alive then return end
    local hud = require("skald/drive/hud")
    hud.pane(o and o.pane or 1, function(wide)
        local mid = wide / 2
        if s.now > 0 then
            local fade = if s.rest > 0 then clamp(s.rest / s.rules.hold, 0.3, 1) else 1
            local text = string.format("%d", s.now * s.chain)
            hud.say(mid, 300, text, { size = 66, align = 0.5, color = { 1, 1, 1, fade }, weight = 0.1 })
            local chain = string.format("x%.1f   %.0f°", s.chain, s.angle)
            hud.say(mid, 334, chain, { size = 24, align = 0.5, color = if s.chain > 1 then GOLD else WHITE })
        elseif s.last and time.now - s.last.at < 1.6 then
            local text = if s.last.kept then `+{s.last.points}` else "LOST"
            local tint = if s.last.kept then GOLD else RED
            hud.say(mid, 300, text, { size = 54, align = 0.5, color = tint, weight = 0.1 })
        end
        local z = s.shown
        if z and time.now - z.at < 3 then
            local text = `{z.title}   {z.points}` .. (if z.of > 0 then `   {z.stars} / {z.of}` else "")
            hud.say(mid, 400, text, { size = 32, align = 0.5, color = WHITE })
        end
        hud.say(mid, 90, string.format("%d", s.total), { size = 34, align = 0.5, color = WHITE, weight = 0.06 })
    end)
end
return D
