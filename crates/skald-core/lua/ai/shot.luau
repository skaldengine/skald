-- Geschosse: Pfeile, Speere, Steine. Sie fliegen im Bogen, bleiben stecken und treffen Kämpfer aus skald/combat
-- und Figuren mit dem Bauteil `health`.
local M = { list = {}, gravity = 9.8 }
local combat = require("skald/combat")
local health = require("skald/health")
local P = require("skald/parts")

-- Richtung, in die man schießen muss, um `to` zu treffen. nil = zu weit
function M.aim(from, to, speed, arc)
    local d, h = dist(from, to), to.y - from.y
    local g, v2 = M.gravity, speed * speed
    local root = v2 * v2 - g * (g * d * d + 2 * h * v2)
    if root < 0 then return nil end
    local a = math.atan((v2 + (if arc then 1 else -1) * math.sqrt(root)) / (g * math.max(d, 0.01)))
    return vector.normalize(flat(to - from)) * math.cos(a) + v3(0, math.sin(a), 0)
end

-- o: { from, dir, speed, by (Kämpfer), act = { damage, poise, sound … }, model, scale, stay }
function M.fire(o)
    local e
    if o.model then e = world:spawn({ model = o.model, pos = o.from, scale = o.scale or 1 }) end
    local s = {
        e = e,
        pos = o.from,
        vel = o.dir * (o.speed or 38),
        by = o.by,
        act = o.act or { damage = 12, poise = 10 },
        left = o.life or 6,
        stay = o.stay or 12,
        trail = o.trail,
    }
    table.insert(M.list, s)
    return s
end

local function point(s)
    if not s.e or not s.e.alive then return end
    local d = vector.normalize(s.vel)
    s.e.pos = s.pos
    s.e:rotate(math.deg(math.atan2(-d.x, -d.z)), math.deg(math.asin(clamp(d.y, -1, 1))))
end

-- Wie nah kommt die Strecke a–b an diese Figur? Der Ort, wenn sie getroffen ist
local function near(s, e, a, b)
    local p = e.pos
    local d = b - a
    local t = clamp(vector.dot(p + v3(0, 1, 0) - a, d) / math.max(vector.dot(d, d), 1e-6), 0, 1)
    local q = a + d * t
    if dist(q, p) < (s.wide or 0.42) and q.y > p.y - 0.1 and q.y < p.y + 1.95 then return q end
    return nil
end
-- Wer sein Leben im Bauteil hat. Rückgabe: true, wenn er getroffen wurde
local function wound(s, a, b, alive)
    for _, h in alive do
        local e, by = h.e, s.by
        if h.dead or not e.alive or by and (e == by.e or h.team ~= "" and h.team == by.team) then continue end
        local q = near(s, e, a, b)
        if q then
            local dir = vector.normalize(s.vel)
            health.hurt(e, s.act.damage, { by = by and by.e, pos = q, dir = dir, kind = "arrow" })
            return true
        end
    end
    return false
end

-- Trifft die Strecke a–b jemanden?
local function struck(s, a, b)
    for _, f in combat.list do
        if not f:dead() and f.e.alive and f.e.hurtable and not (s.by and (f == s.by or f.team == s.by.team)) then
            local q = near(s, f.e, a, b)
            if q then return f, q end
        end
    end
    return nil
end

function M.update(dt)
    if #M.list == 0 then return end
    local alive = {}
    for _, h in P.all("health") do
        if h.e.height > 0 and not combat.of(h.e) then table.insert(alive, h) end
    end
    for k = #M.list, 1, -1 do
        local s = M.list[k]
        s.left -= dt
        if s.stuck or dt <= 0 then
            if s.left <= 0 then
                if s.e then s.e:remove() end
                table.remove(M.list, k)
            end
            continue
        end
        local a = s.pos
        s.vel -= v3(0, M.gravity * dt, 0)
        local b = a + s.vel * dt
        local way = vector.magnitude(b - a)
        local wall = way > 0 and world:ray(a, b - a, way)
        local f, q = struck(s, a, if wall then wall.pos else b)
        if f then
            s.pos = q
            if f.invuln <= 0 then
                combat.damage(f, s.by, s.act, q, vector.normalize(s.vel))
                s.stuck, s.left = true, 0
            else
                combat.damage(f, s.by, s.act, q, vector.normalize(s.vel))
                s.pos = b
                s.by = f -- vorbei: diesen trifft er nicht noch einmal
            end
        elseif #alive > 0 and wound(s, a, if wall then wall.pos else b, alive) then
            s.stuck, s.left = true, 0
        elseif wall then
            s.pos, s.stuck, s.left = wall.pos, true, s.stay
            emit("ai:shot", { pos = wall.pos, normal = wall.normal, entity = wall.entity })
            nav:noise(wall.pos, 7, s.by and s.by.e, { kind = "arrow" })
        else
            s.pos = b
        end
        if s.left <= 0 and not s.stuck then s.stuck = true end
        point(s)
    end
end

return M
