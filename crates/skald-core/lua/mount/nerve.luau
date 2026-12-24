-- Reittiere: Schreck und Vertrauen, Sturz des Reiters, Kampf aus dem Sattel und wen es niedertrampelt.
-- Gehört zu skald/mount.
local who = require("skald/who")
local N = {}

-- Den Reiter abwerfen. o = { vel (m/s zum Schwung des Tiers dazu), rise (Sekunden bis er aufsteht), limp }
function N.throw(h, o)
    local r = h.e.rider
    if not r then return false end
    o = o or {}
    local side = vector.cross(dir_of(h.e.yaw), UP) * (if rand() < 0.5 then 1 else -1)
    r:fall({ vel = o.vel or side * 1.6 + UP * 2.4, rise = o.rise or 0.9, limp = o.limp })
    h:tell("throw", { rider = r })
    return true
end
-- Steigen, wenn es das kann. Solange hört es auf niemanden
function N.rear(h)
    if h.wild > 0 or h.e.swimming or not h.e.grounded or h.free then return end
    h.wild = h:show("rear") or 0.8
    h.s.speed = 0
    h:tell("rear")
end
-- Erschrecken. `k`: 1 lässt ein Tier ohne Vertrauen steigen und durchgehen. `from`: Ort, von dem es flieht
function N.scare(h, k, from)
    if not h.e.alive or h.down then return end
    h.fear = math.min(h.fear + k * (1.2 - h.trust), 2)
    if h.fear < 1 or h.wild > 0 then return end
    local sure = h.e.rider and h.trust > 0.75
    h.fear = 0
    N.rear(h)
    if not sure then
        h.bolt = 2.5
        h.shun = from
        if h.e.rider and h.trust < 0.35 then N.throw(h) end
    end
end
-- Beruhigen: streicheln, füttern, gut zureden
function N.calm(h, k)
    h.fear, h.bolt = 0, 0
    h.trust = clamp(h.trust + (k or 0.02), 0, 1)
end
-- Durchgehen: Es rennt, und niemand hat etwas zu sagen
function N.bolting(h, dt)
    if h.bolt <= 0 then return nil end
    h.bolt -= dt
    local away = if h.shun then flat(h.e.pos - h.shun) else dir_of(h.e.yaw)
    return if vector.magnitude(away) > 0.1 then vector.normalize(away) else dir_of(h.e.yaw)
end

function N.crash(h, speed)
    h:tell("crash", { speed = speed })
    if h.o.throws and h.e.rider and speed > h.o.crash * 1.25 then
        N.throw(h, { vel = dir_of(h.e.yaw) * speed * 0.45 + UP * 3 })
    end
    h:show("hurt")
end

-- Aus dem Sattel zuschlagen: `f` ist der Kämpfer des Reiters aus skald/combat, `a` ein Angriff wie dort. Je schneller
-- das Tier, desto härter. Die linke Hand bleibt am Zügel
function N.strike(h, f, a)
    if not f:ready() or f.e.mounted ~= h.e or f.e.seated < 1 then return false end
    local act = table.clone(a)
    act.damage = (a.damage or 0) * (1 + h.o.charge * clamp(h.s.speed / h.o.gallop, 0, 1))
    f:attack(act)
    f.e:reins("left")
    h.blow = f
    return true
end
-- Nach dem Schlag gehören beide Hände wieder den Zügeln
function N.rest(h)
    local f = h.blow
    if f and (f.free or not f.e.alive) then
        h.blow = nil
        if f.e.alive then f.e:reins("both") end
    end
end

-- Wer im Galopp vor die Hufe kommt
function N.trample(h, dt)
    local o, e = h.o.trample, h.e
    for v, t in h.hit do
        h.hit[v] = if t > dt and v.alive then t - dt else nil
    end
    if not o or h.free or not e.grounded or h.s.speed < h.o.trot * 1.3 then return end
    local d = dir_of(e.yaw)
    local mid = e.pos + d * h.o.long
    for _, v in world:near(mid, e.radius + 1.1) do
        if v == e or v == e.rider or v.height == 0 or v.rider or v.mounted or h.hit[v] then continue end
        local way = flat(v.pos - e.pos)
        if vector.dot(way, d) < 0 or math.abs(v.pos.y - e.pos.y) > 1 then continue end
        if h.friends and h.friends(v) then continue end
        h.hit[v] = 1.2
        local k = h.s.speed / h.o.gallop
        local side = way - d * vector.dot(way, d)
        local push = d * 0.8 + (if vector.magnitude(side) > 0.05 then vector.normalize(side) else v3()) * 0.6
        v:hit(v.pos + UP * v.height * 0.55, push * (o.push or 420) * k)
        if v.alive and (o.damage or 0) > 0 then
            local health = require("skald/health")
            health.hurt(v, o.damage * k, { by = e.rider or e, dir = d, kind = "trample" })
        end
        h:tell("trample", { target = v })
    end
end

-- Kämpfer von skald/combat: Taumelt ein Reiter, fällt er, stürzt sein Tier, stürzt er mit
function N.listen(of)
    on("stagger", function(ev)
        local h = of(ev.f.e)
        if not h then return end
        if ev.f.e == h.e then
            N.scare(h, 0.8, ev.by and ev.by.e.alive and ev.by.e.pos or nil)
        elseif h.o.throws then
            N.throw(h, { vel = (ev.push or v3()) * 2 + UP * 1.8 })
        end
    end)
    on("death", function(ev)
        local h = of(ev.f.e)
        if not h then return end
        if ev.f.e == h.e then h.down, h.dead = true, true end
        N.throw(h, if ev.f.e == h.e then nil else { limp = 0 })
    end)
end

-- Ein Spieler aus skald/player lenkt sich selbst nicht, solange er sitzt
function N.hold(r, on)
    local p = r and who.of(r)
    if not p then return end
    p.held = on or nil
    if not on and p.move then p.move:reset() end
end

return N
