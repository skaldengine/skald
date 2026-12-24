-- Wo jemand ankommt: weit weg von Gegnern, nie in deren Blick, nicht wo gerade jemand fiel, nah bei den eigenen Leuten.
local ring = require("skald/match/ring")
local S = {}

-- Seiten tauschen: Mannschaft 1 kommt dann an den Stellen von 2 an
function S.home(g, team)
    if not g.s.swapped or #g.cfg.teams ~= 2 then return team end
    return if team == g.cfg.teams[1].name then g.cfg.teams[2].name else g.cfg.teams[1].name
end

-- Eine Stelle mit `zone` gehört dem, der diese Zone hält, solange niemand sie ihm streitig macht
local function held(g, p, x)
    if x.zone == "" then return true end
    for i, z in g.cfg.zone do
        local now = g.s.mode.zones and g.s.mode.zones[i]
        if z.name == x.zone and now then return now.owner == g:side(p) and not now.busy and now.k <= 0 end
    end
    return false
end
-- Wer sonst noch steht, einmal für alle Stellen: Mit 64 Spielern wären es sonst Tausende Fragen an die Engine
local function around(g, p)
    local out, side = {}, g:side(p)
    for _, q in g.players do
        if q == p or not q.alive or not q.e or not q.e.alive then continue end
        table.insert(out, { pos = q.e.pos, mate = g:side(q) == side, name = q.name })
    end
    return out
end
local function rate(g, all, x, fresh)
    local notes = {}
    local sum, close = rand(0, 1.5), math.huge
    local mates, n = 0, 0
    for _, q in all do
        local d = dist(q.pos, x.pos)
        if math.abs(q.pos.y - x.pos.y) > 2.5 then d += 5 end
        if d < 1.1 then return -200, { taken = q.name } end
        if q.mate then
            mates += d
            n += 1
        elseif not fresh then
            close = math.min(close, d)
            if d < 45 and nav:sees(q.pos + v3(0, 1.6, 0), x.pos + v3(0, 1.2, 0)) then
                sum -= 14
                notes.seen = q.name
            end
        end
    end
    if close < math.huge then
        notes.enemy = close
        sum += math.min(close, 32)
        if close < 9 then sum -= 25 end
    end
    if n > 0 then sum -= math.min(mates / n, 40) * 0.2 end
    for _, d in g.deaths do
        local age = time.now - d.t
        if age < 6 and dist(d.pos, x.pos) < 8 then
            sum -= (6 - age) * 1.5
            notes.death = true
        end
    end
    return sum, notes
end
-- Ein weites Feld: von ein paar Stellen darin die, von der es am weitesten zu den anderen ist. Vor einer Runde zählt
-- nur, wer für sie schon einen Platz hat, die übrigen stehen noch, wo die letzte endete
local function apart(g, p, x, fresh)
    local best, score
    for _ = 1, 10 do
        local pos = ring.stand(g, x.pos + dir_of(rand(0, 360)) * (x.radius * math.sqrt(rand())))
        if not pos then continue end
        local near = 200
        for _, q in g.players do
            if q == p or not q.alive or not q.e or not q.e.alive or g:side(q) == g:side(p) then continue end
            if not fresh or q.placed == g.s.round then near = math.min(near, dist(q.e.pos, pos)) end
        end
        if not score or near > score then
            best, score = pos, near
        end
    end
    return best or x.pos
end
function S.pick(g, p)
    local home = S.home(g, p.team)
    local fresh = table.find({ "freeze", "wait", "lobby" }, g.s.phase) ~= nil
    local best, score
    local rated, all = {}, around(g, p)
    for _, x in g.cfg.spawn do
        if (x.team == "" or x.team == home or p.team == "") and held(g, p, x) then
            local n, notes = rate(g, all, x, fresh)
            -- Weiter vorn lohnt sich, solange nichts dagegen spricht
            if x.zone ~= "" then n += 9 end
            if ring.past(g, x.pos) then n -= 60 end
            table.insert(rated, { pos = x.pos, score = n, notes = notes })
            if not score or n > score then
                best, score = x, n
            end
        end
    end
    if not best then error(`match: no [[spawn]] for team "{p.team}"`, 0) end
    g.rated = rated
    local pos = best.pos
    p.placed = g.s.round
    if best.radius > 8 then
        pos = apart(g, p, best, fresh)
    elseif best.radius > 0 then
        local a, r = rand(0, 360), best.radius * math.sqrt(rand())
        pos += dir_of(a) * r
        pos = nav.ready and nav:spot(pos) or pos
    end
    return { pos = pos, yaw = best.yaw }
end

return S
