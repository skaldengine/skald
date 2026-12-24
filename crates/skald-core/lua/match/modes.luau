-- Spielarten. Jede ist eine Tabelle: setup, begin (Runde), tick, kill, drop, left (jemand geht), time, goal, marks.
-- Eigene dürfen dazu.
-- once: niemand steht in der Runde wieder auf. needs: Liste der Partie, ohne die es nicht geht.
local modes = {}

local function other(g, team)
    for _, t in g.cfg.teams do
        if t.name ~= team then return t.name end
    end
    return ""
end
modes.other = other
function modes.inside(x, pos)
    local d = pos - x.pos
    return math.abs(d.x) <= x.size.x / 2 and math.abs(d.z) <= x.size.z / 2 and d.y > -1 and d.y < x.size.y
end
local inside = modes.inside

-- Wer die meisten besiegt
modes.deathmatch = { title = "Deathmatch", hint = "Defeat the others" }
function modes.deathmatch.kill(g, p, by, ev)
    if by and g:side(by) ~= g:side(p) then return g:award(by, 1, "kill") end
    -- Die Granate von jemandem, der inzwischen ging: Dafür kann das Opfer nichts
    if not by and ev and ev.by and ev.by.gone then return end
    g:award(p, -1, "own fault")
end

-- Wer übrig bleibt
modes.elimination = { title = "Elimination", hint = "Be the last ones standing", once = true }
local function last_one(g)
    -- Einmal durch alle, nicht je Seite: Ohne Mannschaften ist jeder eine
    local left, n = nil, 0
    for _, p in g.players do
        local side = if p.alive then g:side(p) else left
        if side ~= left then
            left, n = side, n + 1
        end
        if n > 1 then break end
    end
    return n, left
end
function modes.elimination.tick(g)
    local n, left = last_one(g)
    if n <= 1 then g:win(left, "eliminated") end
end
-- Zeit um: mehr Leute, dann mehr Leben
function modes.elimination.time(g)
    local best, score, tie
    for _, side in g:sides() do
        local k = 0
        for _, p in g.players do
            if p.alive and g:side(p) == side then k += 1000 + p.s.f.hp end
        end
        if not score or k > score then
            best, score, tie = side, k, false
        elseif k == score then
            tie = true
        end
    end
    return if tie then nil else best
end

-- Zonen halten --------------------------------------------------------------
modes.zone = { title = "Zone control", hint = "Take the zone and hold it", needs = "zone" }
function modes.zone.begin(g)
    local m = g.s.mode
    m.zones, m.at, m.left = {}, 1, g.cfg.turn
    for i in g.cfg.zone do
        m.zones[i] = { owner = "", by = "", k = 0, busy = false }
    end
end
-- Ohne Mannschaften gehörte die Zone sonst für immer jemandem, den es nicht mehr gibt
function modes.zone.left(g, p)
    if #g.cfg.teams > 0 then return end
    for _, z in g.s.mode.zones or {} do
        if z.owner == p.key then
            z.owner, z.sum = "", 0
        end
        if z.by == p.key then
            z.by, z.k = "", 0
        end
    end
end
function modes.zone.active(g, i) return g.cfg.zone_mode ~= "turn" or g.s.mode.at == i end
function modes.zone.tick(g, dt)
    local m = g.s.mode
    if g.cfg.zone_mode == "turn" then
        m.left -= dt
        if m.left <= 0 then
            m.at, m.left = m.at % #g.cfg.zone + 1, g.cfg.turn
            m.zones[m.at] = { owner = "", by = "", k = 0, busy = false }
            emit("match:zone", { zone = g.cfg.zone[m.at].name, what = "moved" })
        end
    end
    for i, x in g.cfg.zone do
        if not modes.zone.active(g, i) then continue end
        local z = m.zones[i]
        local here, sides = {}, 0
        for _, p in g.players do
            if p.alive and inside(x, p.e.pos) then
                local side = g:side(p)
                if not here[side] then sides += 1 end
                here[side] = here[side] or {}
                table.insert(here[side], p)
            end
        end
        z.busy = sides > 1
        local alone = if sides == 1 then (next(here)) else nil
        if alone and alone ~= z.owner then
            -- Zu mehreren geht es schneller, aber nicht beliebig
            local speed = dt / g.cfg.take * (1 + 0.35 * math.min(#here[alone] - 1, 2))
            if z.by ~= alone then
                z.k -= speed * 1.5
                if z.k <= 0 then z.by, z.k = alone, 0 end
            else
                z.k += speed
            end
            if z.k >= 1 then
                z.owner, z.k = alone, 0
                for _, p in here[alone] do
                    p.points += 5
                end
                emit("match:zone", { zone = x.name, what = "taken", team = alone })
            end
        elseif sides == 0 or alone then
            z.k = math.max(0, z.k - dt / g.cfg.take * 0.5)
        end
        if z.owner ~= "" and not z.busy then
            z.sum = (z.sum or 0) + dt
            if z.sum >= 1 then
                z.sum -= 1
                g:award(z.owner, 1, "zone")
            end
        end
    end
end
function modes.zone.kill(g, p, by)
    if by and g:side(by) ~= g:side(p) then by.points += 1 end
end
-- Wie weit es von einer Zone zur nächsten ist. Mit nur einer: 0
local function apart(g, i)
    local near
    for k, x in g.cfg.zone do
        local d = dist(x.pos, g.cfg.zone[i].pos)
        if k ~= i and (not near or d < near) then near = d end
    end
    return near or 0
end
-- Zu zweit in die Zone, die anderen davor. Wem sie nicht gehört, der geht ganz hinein. Bei mehreren hütet jeder Vierte
-- seine, die anderen ziehen weiter, auch wenn der Weg auf einer großen Karte weit ist
function modes.zone.goal(g, p)
    local best, score
    local rank = g:rank(p)
    for i, x in g.cfg.zone do
        if not modes.zone.active(g, i) then continue end
        local z = g.s.mode.zones[i]
        local mine = z.owner == g:side(p) and not z.busy and z.by ~= modes.other(g, g:side(p))
        local far, spread = apart(g, i), (rank * 7 + i * 13) % 5
        local n = dist(x.pos, p.e.pos) + spread * math.max(1, far / 8)
        if mine and rank % 4 == i % 4 then n -= far * 0.5 elseif mine then n += 18 + far * 1.5 end
        if not score or n < score then
            best, score = i, n
        end
    end
    if not best then return nil end
    local x, z = g.cfg.zone[best], g.s.mode.zones[best]
    local r = math.min(x.size.x, x.size.z) / 2
    if z.owner == g:side(p) and not z.busy then
        return { pos = x.pos, radius = if rank % 3 == 0 then r else r + 5, why = `guards {x.name}`, hold = true }
    end
    local late = z.k > 0 and z.by ~= g:side(p)
    return { pos = x.pos, radius = r * 0.7, why = `takes {x.name}`, urgent = late, hold = true }
end
function modes.zone.marks(g)
    local out = {}
    for i, x in g.cfg.zone do
        if modes.zone.active(g, i) then
            local z = g.s.mode.zones[i]
            table.insert(out, {
                pos = x.pos + v3(0, 2.2, 0), text = x.name, side = z.owner, by = z.by, k = z.k, busy = z.busy,
            })
        end
    end
    return out
end

require("skald/match/flag")(modes)
require("skald/match/bomb")(modes)
require("skald/match/survivor")(modes)
return modes
