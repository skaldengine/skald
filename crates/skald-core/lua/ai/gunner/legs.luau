-- Beine eines Testspielers: Wege auf dem Netz, Ausweichen im Kampf, Springen, wenn er hängt.
local L = {}

-- Woanders hin. Der Weg wird höchstens alle halbe Sekunde neu gesucht, ein weiter zu einem festen Ziel seltener
function L.go(b, pos, o)
    o = o or {}
    local same = b.to and dist(b.to, pos) < 0.8 and math.abs(b.to.y - pos.y) < 1.5
    b.run, b.near = o.run ~= false, o.near or 0.7
    if same and b.path[1] and time.now - (b.planned or -9) < 2.5 + math.min(dist(b.e.pos, pos) / 20, 8) then return end
    if time.now - (b.planned or -9) < 0.4 and b.path[1] then return end
    b.to, b.planned = pos, time.now
    local p = nav.ready and nav:path(b.e.pos, pos)
    b.path, b.at = if p then p.points else { pos }, 1
    if #b.path > 1 then b.at = 2 end
end
function L.halt(b)
    b.to, b.path, b.at = nil, {}, 1
end
function L.there(b) return b.to == nil or b.path[b.at] == nil end
-- Rennt er nur noch? Rennen geht bloß nach vorn: Wer sich nach jedem Verfolger umdreht, kommt rückwärts nicht davon.
-- Steht einer auf dem Weg, wehrt er sich
function L.bolts(b)
    if b.mode ~= "goal" or not b.goal or not b.goal.run or L.there(b) then return false end
    if not b.sees or not b.way then return true end
    local at = b.foe.e.pos
    return dist(at, b.e.pos) > 16 or math.abs(wrap(yaw_to(b.e.pos, at) - b.way)) > 50
end

local function follow(b, dt)
    local e = b.e
    local p = b.path[b.at]
    while p do
        local last = b.at == #b.path
        if dist(p, e.pos) > (if last then b.near else 0.45) then break end
        b.at += 1
        p = b.path[b.at]
    end
    if not p then
        b.to = nil
        return nil
    end
    -- Hängt er? Erst springen, dann neu suchen
    if vector.magnitude(flat(e.vel)) < 0.5 then b.stuck += dt else b.stuck = math.max(0, b.stuck - dt * 2) end
    if b.stuck > 0.5 then b.jump = 0.1 end
    if b.stuck > 1.2 then
        b.stuck, b.planned = 0, nil
        b.side = -b.side
        b.dodge = 0.5
        L.halt(b)
        return nil
    end
    b.way = yaw_to(e.pos, p)
    return dir_of(b.way)
end
-- Ist da Platz zum Ausweichen? Sonst zur anderen Seite
local function room(b, dir)
    local e = b.e
    if nav.ready then
        local to, wall = nav:walk(e.pos, e.pos + dir * 1.3)
        return not wall or dist(to, e.pos) > 0.9
    end
    return world:ray(e.pos + v3(0, 0.6, 0), dir, 1.1) == nil
end
local function dance(b, dt)
    local foe = b.foe
    if not foe or not b.sees then return v3() end
    b.turn -= dt
    if b.turn <= 0 then
        b.turn = rand(0.35, 1.1)
        b.side = if rand() < 0.6 then -b.side else b.side
        b.still = rand() > b.l.dance
    end
    local to = dir_of(yaw_to(b.e.pos, foe.e.pos))
    local across = vector.cross(to, UP) * b.side
    local d = b.far or dist(b.e.pos, foe.e.pos)
    local want = b.best or 12
    local step = if d > want * 1.35 then 0.8 elseif d < want * 0.55 then -0.8 else 0
    local dir = to * step + (if b.still then v3() else across)
    if vector.magnitude(dir) < 0.05 then return v3() end
    if not room(b, vector.normalize(dir)) then
        b.side = -b.side
        dir = across * -1
        if not room(b, dir) then return v3() end
    end
    return dir
end

-- Wo alle stehen, einmal je Schritt für alle Testspieler zusammen: Fragte jeder selbst, wären es bei 32 tausend Fragen
-- an die Engine, sechzigmal in der Sekunde
local crowd, asked = {}, nil
local function around()
    if asked == time.now then return crowd end
    crowd, asked = {}, time.now
    for _, m in require("skald/shooter").list do
        if m.e.alive and not m:dead() then table.insert(crowd, { e = m.e, pos = flat(m.e.pos) }) end
    end
    return crowd
end

function L.step(b, c, dt)
    local e = b.e
    local dir
    if b.mode == "fight" then dir = dance(b, dt) else dir = follow(b, dt) end
    dir = dir or v3()
    if (b.dodge or 0) > 0 then
        b.dodge -= dt
        dir = dir_of(b.yaw - 90) * b.side
    end
    -- Freunde nicht anrempeln
    local here = flat(e.pos)
    for _, m in around() do
        local d = here - m.pos
        local n = vector.magnitude(d)
        if n < 0.95 and n > 0.01 and m.e ~= e then dir += d / n * (0.95 - n) * 1.4 end
    end
    local n = vector.magnitude(dir)
    if n > 0.05 then
        if n > 1 then dir = dir / n end
        c.y, c.x = vector.dot(dir, dir_of(c.yaw)), vector.dot(dir, dir_of(c.yaw - 90))
    end
    -- Wer etwas trägt, rennt damit auch unter Feuer, solange ihm keiner im Weg steht
    local loose = b.s.carries ~= nil and b.foe and dist(b.foe.e.pos, e.pos) > 9
    c.run = b.run and b.mode ~= "fight" and (b.bolts or loose or not b.sees)
    b.jump = math.max(0, b.jump - dt)
    c.jump = b.jump > 0
end

return L
