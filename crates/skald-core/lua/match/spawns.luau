-- Wo jemand ankommt: weit weg von Gegnern, nie in deren Blick, nicht wo gerade jemand fiel, nah bei den eigenen Leuten.
local S = {}

-- Seiten tauschen: Mannschaft 1 kommt dann an den Stellen von 2 an
function S.home(g, team)
    if not g.s.swapped or #g.cfg.teams ~= 2 then return team end
    return if team == g.cfg.teams[1].name then g.cfg.teams[2].name else g.cfg.teams[1].name
end

local function rate(g, p, x, fresh)
    local notes = {}
    local sum, close = rand(0, 1.5), math.huge
    local mates, n = 0, 0
    for _, q in g.players do
        if q == p or not q.alive or not q.e then continue end
        local d = dist(q.e.pos, x.pos)
        if math.abs(q.e.pos.y - x.pos.y) > 2.5 then d += 5 end
        if d < 1.1 then return -200, { taken = q.name } end
        if g:side(q) == g:side(p) then
            mates += d
            n += 1
        elseif not fresh then
            close = math.min(close, d)
            if d < 45 and nav:sees(q.e.pos + v3(0, 1.6, 0), x.pos + v3(0, 1.2, 0)) then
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
function S.pick(g, p)
    local home = S.home(g, p.team)
    local fresh = g.s.phase == "freeze" or g.s.phase == "wait"
    local best, score
    local rated = {}
    for _, x in g.cfg.spawn do
        if x.team == "" or x.team == home or p.team == "" then
            local n, notes = rate(g, p, x, fresh)
            table.insert(rated, { pos = x.pos, score = n, notes = notes })
            if not score or n > score then
                best, score = x, n
            end
        end
    end
    if not best then error(`match: no [[spawn]] for team "{p.team}"`, 0) end
    g.rated = rated
    local pos = best.pos
    if best.radius > 0 then
        local a, r = rand(0, 360), best.radius * math.sqrt(rand())
        pos += dir_of(a) * r
        pos = nav.ready and nav:spot(pos) or pos
    end
    return { pos = pos, yaw = best.yaw }
end

return S
