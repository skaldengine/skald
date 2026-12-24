-- Tiere lenken: Ein Vierbeiner geht nur dorthin, wohin er schaut. Laufen zu einem Ziel, stehen, sich umdrehen, und
-- reiten. Der Zustand `s` ist eine Tabelle mit s.e = Tier, sie gehört dem Aufrufer.
local M = {}

-- Freie Strecke in Richtung yaw, Steigungen des Geländes zählen nicht als Wand
local function free(e, yaw, reach)
    local d = dir_of(yaw)
    local rise = world:ground(e.pos.x + d.x * reach, e.pos.z + d.z * reach, e.pos.y + 1.2) - e.pos.y
    local way = vector.normalize(d + UP * clamp(rise / reach, -0.7, 0.7))
    local hit = world:ray(e.pos + UP * 0.55 * e.scale, way, reach)
    return if hit and hit.normal.y < 0.6 then hit.dist else reach
end

-- Zum Punkt `to` laufen, höchstens `speed`. o = { turn = Grad je Sekunde, others = Zustände, denen es ausweicht,
-- stop = Abstand, in dem es anhält }. Gibt die Entfernung zum Ziel zurück.
function M.steer(s, to, speed, o, dt)
    local e = s.e
    s.speed = s.speed or 0
    local far = vector.magnitude(flat(to - e.pos))
    s.look = (s.look or rand(0, 0.15)) - dt
    -- Mit einem Netz der Wege führt der nächste Ort um Wände herum
    if s.look <= 0 and nav.ready and far > 1.5 then s.via = nav:next(e.pos, to) end
    if not nav.ready or far <= 1.5 then s.via = nil end
    local way = flat((s.via or to) - e.pos)
    local near = vector.magnitude(way)
    way = if near > 0.01 then way / near else dir_of(e.yaw)
    for _, w in o.others or {} do
        if w.e ~= e and w.e.alive then
            local d = flat(e.pos - w.e.pos)
            local l = vector.magnitude(d)
            if l < 2.0 and l > 0.01 then way += d / l * (2.0 - l) * 0.7 end
        end
    end
    -- Fels voraus: zur freieren Seite. Siebenmal in der Sekunde genügt.
    if s.look <= 0 then
        s.look, s.dodge = 0.15, 0
        local reach = 1.2 + s.speed * 0.45
        local ahead = yaw_to(v3(), way)
        if s.speed > 0.6 and free(e, ahead, reach) < math.min(reach, near) then
            s.dodge = if free(e, ahead + 40, reach) >= free(e, ahead - 40, reach) then 62 else -62
        end
    end
    -- Der Strahl geht über niedrige Steine hinweg: Kommt es nicht vom Fleck, geht es seitlich herum
    local gone = if s.was then vector.magnitude(flat(e.pos - s.was)) else 1
    s.was = e.pos
    s.stuck = if s.speed > 0.6 and gone < s.speed * dt * 0.25 then (s.stuck or 0) + dt else 0
    if s.stuck > 0.35 then
        s.stuck, s.around, s.side = 0, 0.9, -(s.side or -1)
    end
    s.around = math.max(0, (s.around or 0) - dt)
    if s.around > 0 then s.dodge = s.side * 105 end
    local yaw = yaw_to(v3(), way) + (s.dodge or 0)
    local off = math.abs(wrap(yaw - e.yaw))
    local want = speed * (s.pace or 1)
    if off > 100 then
        want = math.min(want, 1.2)
    elseif off > 45 then
        want *= 0.6
    end
    if far < (o.stop or 0.5) then want = 0 end
    s.speed = damp(s.speed, want, if want > s.speed then 2.6 else 4.5, dt)
    if want > 0 then turn(e, yaw, (o.turn or 150) * (0.75 + 0.15 * math.min(s.speed, 4)), dt) end
    e.vel = dir_of(e.yaw) * s.speed
    return far
end

-- Auslaufen und stehen bleiben
function M.halt(s, dt)
    s.speed = damp(s.speed or 0, 0, 5, dt)
    if s.speed < 0.05 then s.speed = 0 end
    s.e.vel = dir_of(s.e.yaw) * s.speed
end

-- Im Stand zu einem Punkt drehen, erst wenn der Blick allein nicht mehr reicht
function M.face(s, at, dt)
    local off = wrap(yaw_to(s.e.pos, at) - s.e.yaw)
    if math.abs(off) > 35 or s.turning then
        turn(s.e, s.e.yaw + off, 110, dt)
        s.turning = math.abs(off) > 6
    end
end

-- Reiten mit der Kamera als Bezug: x, y wie input.x und input.y, sprint = Galopp.
-- o = { walk, trot, gallop (m/s), turn (Grad je Sekunde), cam (Kamera dieses Reiters, sonst die erste) }
function M.ride(s, x, y, sprint, o, dt)
    local e = s.e
    s.speed = s.speed or 0
    local eye = o.cam or cam
    local ahead = vector.normalize(flat(eye.target - eye.pos))
    local way = ahead * y + vector.cross(ahead, UP) * x
    local push = math.min(vector.magnitude(way), 1)
    if push < 0.1 then
        M.halt(s, dt)
        return
    end
    local yaw = yaw_to(v3(), way)
    local off = math.abs(wrap(yaw - e.yaw))
    local want = if sprint then o.gallop or 11 elseif push > 0.6 then o.trot or 3.6 else o.walk or 1.6
    -- Enge Bögen nur langsam
    want *= if off > 120 then 0.25 elseif off > 60 then 0.55 else 1
    s.speed = damp(s.speed, want, if want > s.speed then 1.1 else 2.2, dt)
    local rate = (o.turn or 120) * (1 - 0.5 * clamp(s.speed / (o.gallop or 11), 0, 1))
    s.bend = damp(s.bend or 0, clamp(wrap(yaw - e.yaw) * 3, -rate, rate), 6, dt)
    e.yaw += s.bend * dt
    e.vel = dir_of(e.yaw) * s.speed
end

return M
