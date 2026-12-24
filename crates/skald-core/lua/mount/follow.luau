-- Reittiere ohne Reiter: auf Ruf kommen, folgen, warten, frei grasen. Gehört zu skald/mount.
local beast = require("skald/beast")
local gait, sky = require("skald/mount/gait"), require("skald/mount/sky")
local F = {}

-- Sieht gerade jemand auf diesen Ort?
local function seen(p)
    for n = 1, math.max(cam.views, 1) do
        local v = cam:view(n)
        local way = p - v.pos
        local far = vector.magnitude(way)
        if far < 6 then return true end
        local ahead = v.target - v.pos
        if vector.magnitude(ahead) > 0.01 and vector.dot(way / far, vector.normalize(ahead)) > 0.4 then
            if not world:ray(v.pos, way / far, far - 1) then return true end
        end
    end
    return false
end
-- Zu weit weg oder unterwegs hängen geblieben: Es kommt von irgendwo her, wo niemand hinsieht
local function appear(h, to)
    local e = h.e
    local back = flat(cam.pos - cam.target)
    local first = if vector.magnitude(back) > 0.01 then yaw_to(v3(), back) else 0
    for i = 0, 17 do
        local yaw = first + (if i % 2 == 0 then 1 else -1) * math.ceil(i / 2) * 20
        local p = to + dir_of(yaw) * h.o.near
        local y = world:ground(p.x, p.z, to.y + 5)
        p = v3(p.x, y, p.z)
        local pool = world:water(p.x, p.z, y)
        local even = math.abs(world:ground(p.x + 1, p.z, y + 2) - world:ground(p.x - 1, p.z, y + 2)) < 1
        if even and math.abs(y - to.y) < 8 and not (pool and pool.depth > h.o.wade) and not seen(p + UP) then
            e.pos, e.yaw = p, yaw_to(p, to)
            h.s.speed, h.s.via, h.s.was, h.s.stuck = h.o.trot, nil, nil, 0
            h:tell("appear")
            return true
        end
    end
    return false
end

-- Auslaufen und stehen
local function halt(h, dt)
    h.s.e = h.e
    beast.halt(h.s, dt)
end
-- Laufen, wohin es soll. Gibt die Entfernung zurück
local function run(h, to, speed, stop, dt)
    local s, e = h.s, h.e
    local far = dist(e.pos, to)
    -- Wo es nicht weitergeht, bleibt es stehen, statt hineinzufallen
    local b = s.speed > 0.4 and gait.ahead(h, dir_of(e.yaw), 1 + h.o.long + s.speed * 0.4) or nil
    if b and b.kind ~= "jump" and b.kind ~= "wall" and b.far < far then speed = 0 end
    if far < h.best - 0.5 then
        h.best, h.lost = far, 0
    elseif far > stop + 1 then
        h.lost += dt
    end
    s.e, s.bend = e, 0
    beast.steer(s, to, speed, { turn = h.o.turn, stop = stop, others = h.others }, dt)
    return far
end
local function arrive(h)
    h.mode = "stay"
    h:tell("here", { who = h.who })
end

local function come(h, dt)
    local w, o, e = h.who, h.o, h.e
    if not w or not w.alive then
        h.mode = "stay"
        return
    end
    local far = dist(e.pos, w.pos)
    local calls = h.mode == "come"
    local stop = if calls then e.radius + 1.6 else o.gap
    if h.free or e.flying then
        if sky.toward(h, w.pos, dt) < o.air and sky.low(h) < 2 then
            h.s.speed = 0
            if calls then arrive(h) end
        end
        return
    end
    if (far > o.far or h.lost > 7) and appear(h, w.pos) then
        h.best, h.lost = math.huge, 0
        return
    end
    -- Geht der andere weiter, zählt der Weg zu seinem neuen Ort. Sonst gälte es als hängen geblieben, nur weil der
    -- Abstand gleich bleibt
    if not h.last or dist(w.pos, h.last) > 2 then
        h.last, h.best = w.pos, math.huge
    end
    -- Beim Folgen erst loslaufen, wenn der Abstand wirklich größer wird
    h.goes = far > stop + (if h.goes then 0.3 else 2)
    if not h.goes then
        halt(h, dt)
        if calls and h.s.speed < 0.5 then arrive(h) end
        return
    end
    local speed = if far > 16 then o.gallop * 0.85 elseif far > 6 then o.trot else o.walk
    run(h, w.pos, speed, stop, dt)
end

-- Frei: ein paar Schritte, grasen, ein paar Schritte
local function roam(h, dt)
    h.idle -= dt
    if h.spot then
        if run(h, h.spot, h.o.walk, 0.8, dt) < 1.2 or h.lost > 3 then
            h.spot, h.idle = nil, h:show("graze") or rand(4, 9)
        end
        return
    end
    halt(h, dt)
    if h.idle <= 0 and h.e.clip ~= "graze" then
        local p = h.home + dir_of(rand(0, 360)) * rand(2, h.o.roam)
        h.spot, h.best, h.lost = p, math.huge, 0
    end
end
local function stay(h, dt)
    halt(h, dt)
    h.idle -= dt
    if h.idle > 0 or h.s.speed > 0 then return end
    local list = h.o.idles
    h.idle = (#list > 0 and h:show(list[math.random(#list)]) or 0) + rand(5, 14)
end

function F.go(h, mode, w)
    h.mode, h.who, h.best, h.lost, h.spot, h.goes = mode, w, math.huge, 0, nil, false
    h.idle, h.last = rand(2, 6), nil
    if mode == "free" then h.home = h.e.pos end
    if h.e.clip == "graze" and mode ~= "free" then h.e:stop(0.4) end
end
function F.tick(h, dt)
    if h.free and h.mode ~= "come" and h.mode ~= "follow" then
        sky.go(h, v3(), dt, { down = sky.low(h) > 0.1 })
    elseif h.mode == "come" or h.mode == "follow" then
        come(h, dt)
    elseif h.e.flying then
        -- Ohne Reiter kommt es herunter
        sky.go(h, v3(), dt, { down = true })
    elseif h.mode == "free" then
        roam(h, dt)
    else
        stay(h, dt)
    end
end

return F
