-- Reittiere in der Luft: Beine und Flügel (`[beast.wings]`) heben ab und landen, ein freier Körper (`body`) wie ein
-- Drache oder eine Seeschlange zieht sich hinter seinem Kopf her. Gehört zu skald/mount.
local creature = require("skald/creature")
local S = {}

-- Boden oder Wasser unter einem Ort
local function under(p)
    local y = world:ground(p.x, p.z, p.y)
    local pool = world:water(p.x, p.z, p.y)
    return if pool then math.max(y, pool.y) else y
end

function S.start(h)
    local s, e, o = h.s, h.e, h.o
    if h.free then
        -- Schon beim ersten Bild liegt der Leib gerade hinter dem Kopf
        s.at, s.yaw = s.at or e.pos, s.yaw or e.yaw
        h.trail = creature.trail(e, { pos = s.at, yaw = s.yaw, length = o.length, wave = o.wave })
        creature.drop(e) -- diesen hier führt das Reittier selbst
    end
end
function S.off(h)
    h.e.flying, h.s.sky, h.s.nose = true, true, 12
    h:tell("fly")
end
function S.low(h)
    local p = if h.free then h.s.at else h.e.pos
    return p.y - under(p)
end

-- way: Richtung in der Welt, Länge 0 bis 1. c = { sprint, up, down }
function S.go(h, way, dt, c)
    local e, s, o = h.e, h.s, h.o
    local p = if h.free then s.at else e.pos
    local yaw = if h.free then s.yaw else e.yaw
    local push = math.min(vector.magnitude(flat(way)), 1)
    local high = p.y - under(p)
    local clear = if h.free then e.radius * 1.4 else 0
    local lands = c.down and high < clear + 5
    local want = if push < 0.1 then o.glide elseif c.sprint and not s.spent then o.dash else o.air
    if lands then want = if push < 0.1 then 3 else o.glide end
    -- Ein freier Körper bleibt liegen, wo man ihn hinlegt
    if h.free and push < 0.1 and not c.up and high < clear + 0.6 then want = 0 end
    local tilt = (if c.up then o.climb else 0) - (if c.down then o.dive else 0)
    if h.free and want == 0 then tilt = 0 end
    local dir = dir_of(yaw)
    local ahead = p + dir * (s.speed * 0.9 + 2)
    if not lands and s.speed > 1 then
        -- Den Hang hinauf, bevor er da ist
        local rise = under(ahead + UP * 40) + clear + 1.5 - p.y
        if rise > 0 then tilt = math.max(tilt, clamp(math.deg(math.atan2(rise, s.speed * 0.9 + 2)) + 6, 0, 55)) end
        local wall = world:ray(p + UP * (clear + 0.8), dir, s.speed * 0.8 + 3)
        if wall and wall.normal.y < 0.6 then
            tilt = 50
            want = math.min(want, 2 + wall.dist)
        end
    end
    s.nose = damp(s.nose, tilt, 2.2, dt)
    -- Im Steigen wird es langsamer, im Sturz schneller
    local a = math.rad(s.nose)
    want *= 1 - 0.45 * math.sin(a)
    s.speed += clamp(want - s.speed, -o.brake * dt, o.push * 1.5 * dt)
    local off = if push < 0.1 then 0 else wrap(yaw_to(v3(), way) - yaw)
    local rate = math.min(o.turn, math.deg(o.agile * 1.4 / math.max(s.speed, 3)))
    s.bend = damp(s.bend, clamp(off * 2, -rate, rate), 2.5, dt)
    yaw += s.bend * dt
    h:breathe(c.sprint and push > 0.1 and s.speed > o.air, dt)
    local vel = dir_of(yaw) * math.cos(a) * s.speed + UP * math.sin(a) * s.speed
    if not h.free then
        e.yaw, e.vel, s.was = yaw, vel, e.pos
        return
    end
    p += vel * dt
    p = v3(p.x, math.max(p.y, under(p + UP * 3) + clear), p.z)
    s.at, s.yaw = p, yaw
    creature.pull(h.trail, p)
    creature.place(h.trail)
end

-- Ohne Reiter zu jemandem fliegen und neben ihm landen. Gibt die Entfernung zurück
function S.toward(h, to, dt)
    local p = if h.free then h.s.at else h.e.pos
    local way = flat(to - p)
    local far = vector.magnitude(way)
    local wide = h.o.air * 1.6
    S.go(h, if far > 3 then way / far else v3(), dt, { down = far < wide, up = far > wide and p.y < to.y + 8 })
    return far
end

return S
