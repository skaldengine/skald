-- Spielarten. Jede ist eine Tabelle: setup, begin (Runde), tick, kill, drop, time, goal, marks. Eigene dürfen dazu.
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
function modes.deathmatch.kill(g, p, by)
    if by and g:side(by) ~= g:side(p) then g:award(by, 1, "kill") else g:award(p, -1, "own fault") end
end

-- Wer übrig bleibt
modes.elimination = { title = "Elimination", hint = "Be the last ones standing", once = true }
local function last_one(g)
    local left, n = nil, 0
    for _, side in g:sides() do
        if g:alive_in(side) > 0 then
            left, n = side, n + 1
        end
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
-- Zu zweit in die Zone, die anderen davor. Wem sie nicht gehört, der geht ganz hinein
function modes.zone.goal(g, p)
    local best, score
    for i, x in g.cfg.zone do
        if not modes.zone.active(g, i) then continue end
        local z = g.s.mode.zones[i]
        local mine = z.owner == g:side(p) and z.by ~= modes.other(g, g:side(p))
        local n = dist(x.pos, p.e.pos) + (if mine then 18 else 0) + ((p.n * 7 + i * 13) % 5)
        if not score or n < score then
            best, score = i, n
        end
    end
    if not best then return nil end
    local x, z = g.cfg.zone[best], g.s.mode.zones[best]
    local r = math.min(x.size.x, x.size.z) / 2
    if z.owner == g:side(p) and not z.busy then
        return { pos = x.pos, radius = if p.n % 3 == 0 then r else r + 5, why = `guards {x.name}`, hold = true }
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

-- Fahnen holen ----------------------------------------------------------------
modes.flag = { title = "Capture the flag", hint = "Bring their flag to yours", needs = "flag" }
function modes.flag.begin(g)
    g.s.mode.flags = {}
    for i, f in g.cfg.flag do
        g.s.mode.flags[i] = { team = f.team, state = "home", pos = f.pos, by = "", t = 0 }
    end
    for _, p in g.players do
        p.s.carries = nil
    end
end
local function flag_model(g, i, f, who)
    local m = g.cfg.flag[i].model
    if m == "" or require("skald/shooter").quiet then return end
    g.models = g.models or {}
    local e = g.models[i]
    if not e or not e.alive then
        e = world:spawn({ model = m, pos = f.pos })
        g.models[i] = e
    end
    -- Auf dem Rücken des Trägers, sonst dort, wo sie steht oder liegt
    g.backs = g.backs or {}
    if who and who.e.alive then
        if g.backs[i] ~= who.key then e:attach(who.e, "chest", v3(0, 0.1, 0.22), v3(0, 0, 12)) end
        g.backs[i] = who.key
        e.visible = who ~= g.me or not who.s.first
    elseif g.backs[i] then
        e:detach()
        e:teleport(f.pos, 0)
        e.visible, g.backs[i] = true, nil
    end
end
local function carrier(g, f)
    for _, p in g.players do
        if p.key == f.by then return p end
    end
    return nil
end
-- Beim Mitspieler, wo niemand `tick` rechnet
function modes.flag.show(g)
    for _, p in g.players do
        p.s.carries = nil
    end
    for i, f in g.s.mode.flags or {} do
        local p = f.state == "carried" and carrier(g, f) or nil
        if p then p.s.carries = f.team end
        flag_model(g, i, f, p)
    end
end
function modes.flag.tick(g, dt)
    for i, f in g.s.mode.flags do
        local home = g.cfg.flag[i].pos
        if f.state == "carried" then
            local p = carrier(g, f)
            if not p or not p.alive then
                f.state, f.t = "lost", g.cfg.recall
                if p then p.s.carries = nil end
            else
                f.pos = p.e.pos
                for j, own in g.s.mode.flags do
                    if own.team == p.team and own.state == "home" and dist(p.e.pos, g.cfg.flag[j].pos) < 1.6 then
                        f.state, f.pos, f.by, p.s.carries = "home", home, "", nil
                        p.points += 10
                        emit("match:flag", { team = f.team, p = p, what = "captured" })
                        g:award(p, 1, "flag")
                    end
                end
            end
        else
            for _, p in g.players do
                if not p.alive or dist(p.e.pos, f.pos) > 1.3 or math.abs(p.e.pos.y - f.pos.y) > 1.6 then continue end
                if p.team ~= f.team and not p.s.carries then
                    f.state, f.by, p.s.carries = "carried", p.key, f.team
                    emit("match:flag", { team = f.team, p = p, what = "taken" })
                    break
                elseif p.team == f.team and f.state == "lost" then
                    f.state, f.pos = "home", home
                    p.points += 3
                    emit("match:flag", { team = f.team, p = p, what = "returned" })
                    break
                end
            end
            if f.state == "lost" then
                f.t -= dt
                if f.t <= 0 then
                    f.state, f.pos = "home", home
                    emit("match:flag", { team = f.team, what = "returned" })
                end
            end
        end
        flag_model(g, i, f, f.state == "carried" and carrier(g, f))
    end
end
function modes.flag.kill(g, p, by)
    if by and g:side(by) ~= g:side(p) then by.points += if p.s.carries then 3 else 1 end
end
function modes.flag.goal(g, p)
    local own, theirs, base
    for i, f in g.s.mode.flags do
        if f.team == p.team then
            own, base = f, g.cfg.flag[i].pos
        else
            theirs = f
        end
    end
    if p.s.carries and base then
        return { pos = base, radius = 0.8, exact = true, why = "brings the flag home", urgent = true }
    end
    if own and own.state == "lost" then
        return { pos = own.pos, radius = 0.6, why = "returns the flag", urgent = true }
    end
    if own and own.state == "carried" and p.n % 2 == 0 then
        return { pos = own.pos, radius = 2, why = "hunts the carrier", urgent = true }
    end
    if p.n % 4 == 3 and own then return { pos = base, radius = 6, why = "guards the flag", hold = true } end
    if not theirs then return nil end
    if theirs.state == "carried" then return { pos = theirs.pos, radius = 4, why = "escorts the carrier" } end
    local close = dist(theirs.pos, p.e.pos) < 8
    return { pos = theirs.pos, radius = 0.6, why = "goes for the flag", urgent = close }
end
function modes.flag.marks(g)
    local out = {}
    for _, f in g.s.mode.flags do
        table.insert(out, {
            pos = f.pos + v3(0, 2.1, 0), icon = "flag", side = f.team, k = 0, busy = f.state ~= "home",
            mine = g.me and f.by == g.me.key,
        })
    end
    return out
end

require("skald/match/bomb")(modes)
return modes
