-- Kamera für Gespräche. Beide Köpfe stehen dort im Bild, wo sie hingehören: Bei festem Bildwinkel sieht man eine
-- Strecke von einem Kreisbogen aus immer unter demselben Winkel (Lino & Christie 2015), darauf wird der Ort gesucht.
-- Die Kamera bleibt auf einer Seite der Achse, weicht Hindernissen aus, atmet leicht und stellt auf die Augen scharf.
local camera = require("skald/camera")
local C = { held = false, wide = 16 / 9 }
local side, shot, from = 1, nil, nil
local clock = 0

local function norm(v)
    local n = vector.magnitude(v)
    return if n > 1e-4 then v / n else v3(0, 0, -1)
end
-- Augenhöhe: der Kopf der Figur, sonst geschätzt
local heads = {}
local seen = {}
function C.head(e, bone)
    if type(e) == "vector" then return e end
    -- Wer fort ist, bleibt im Bild dort, wo er zuletzt war
    if not e.alive then return seen[e.id] or cam.target end
    local b = heads[e] or bone or "head"
    if b then
        local ok, p = pcall(function() return e:bone(b) end)
        if ok then
            seen[e.id] = p + UP * 0.06 * e.scale
            return seen[e.id]
        end
        heads[e] = false
    end
    seen[e.id] = e.pos + UP * 1.6 * e.scale
    return seen[e.id]
end
-- Wer mitten im Gespräch verschwand, hat keinen Ort mehr
local function gone(e) return type(e) ~= "vector" and not e.alive end
-- Wackeln einer Schulterkamera: wenige langsame Schwingungen, deren Verhältnis nie aufgeht
local function breath(t, k)
    return math.sin(t * 0.83 + k) * 0.5 + math.sin(t * 1.37 + k * 2.3) * 0.3 + math.sin(t * 2.71 + k * 4.1) * 0.12
end
C.breath = breath

-- Was zwischen Kamera und Kopf steht, ab 0
local function blocked(p, targets)
    local bad = 0
    for _, h in targets do
        local d = h - p
        local far = vector.magnitude(d)
        local right = norm(vector.cross(d, UP)) * 0.12
        for _, o in { v3(), right, -right } do
            local hit = world:ray(p + o, d / far, far - 0.25)
            if hit then bad += 1 end
        end
    end
    -- Nicht in einer Wand stehen
    for _, d in { v3(1, 0, 0), v3(-1, 0, 0), v3(0, 0, 1), v3(0, 0, -1), UP } do
        if world:ray(p, d, 0.22) then bad += 0.7 end
    end
    if p.y < world:ground(p.x, p.z) + 0.35 then bad += 4 end
    return bad
end
-- Ort auf dem Kreisbogen: a und b unter dem Winkel `alpha`, `near` so weit von b entfernt
local function on_arc(a, b, alpha, near, s)
    local d = v3(b.x - a.x, 0, b.z - a.z)
    local far = math.max(vector.magnitude(d), 0.3)
    local dir = d / far
    -- Dreieck a, b, Kamera: Winkel bei a aus dem Sinussatz
    local at_a = if near
        then math.asin(clamp(near * math.sin(alpha) / far, 0.02, 1))
        else (math.pi - alpha) / 2
    local to_a = far * math.sin(math.pi - alpha - at_a) / math.sin(alpha)
    local right = vector.cross(dir, UP) * s
    return a + dir * (math.cos(at_a) * to_a) + right * (math.sin(at_a) * to_a)
end
-- Blickziel so drehen, dass `head` bei x (−1 bis 1) und y im Bild steht
local function aim(p, head, x, y, fov)
    local d = head - p
    local far = vector.magnitude(d)
    local tall = math.tan(math.rad(fov) / 2)
    local yaw = math.deg(math.atan2(-d.x, -d.z)) + math.deg(math.atan(x * tall * C.wide))
    local pitch = math.asin(clamp(d.y / far, -1, 1)) - math.atan(y * tall)
    return p + (dir_of(yaw) * math.cos(pitch) + UP * math.sin(pitch)) * far
end

-- Einstellungen: a spricht oder ist wichtig, b hört zu. Ergebnis: Ort, Blickziel, Bildwinkel, Schärfe, Blende
local KINDS = {
    over = { fov = 34, near = 1.12, spread = 0.96, x = 0.30, up = 0.08, aperture = 0.45, push = 0.03 },
    medium = { fov = 32, back = 1.75, turn = 24, x = 0.16, up = 0.02, aperture = 0.55 },
    close = { fov = 26, back = 1.25, turn = 17, x = 0.12, up = 0.0, aperture = 0.75 },
    two = { fov = 36, spread = 0.72, x = nil, up = -0.05, aperture = 0.3, push = 0.05 },
    wide = { fov = 46, spread = 0.30, x = nil, up = 0.75, aperture = 0.0, push = 0.05 },
}
C.kinds = KINDS
local function place(kind, a, b, k, s, more)
    local fov = k.fov
    local across = 2 * math.atan(math.tan(math.rad(fov) / 2) * C.wide)
    if kind == "two" or kind == "wide" then
        local p = on_arc(a, b, across * k.spread, nil, s)
        local mid = (a + b) / 2
        p = v3(p.x, mid.y + k.up, p.z)
        p = mid + (p - mid) * (1 + more * 0.25)
        return p, mid - UP * (if kind == "wide" then 0.55 else 0.12), fov
    end
    if kind == "over" then
        local p = on_arc(a, b, across * k.spread * 0.5, k.near + more * 0.3, s)
        p = v3(p.x, b.y + k.up + more * 0.12, p.z)
        -- a im freien Drittel, die Schulter von b am anderen Rand
        return p, aim(p, a, -k.x * s, 0.16, fov), fov
    end
    local to_b = norm(v3(b.x - a.x, 0, b.z - a.z))
    local yaw = yaw_to(v3(), to_b) - s * (k.turn + more * 14)
    local p = a + dir_of(yaw) * k.back * (1 + more * 0.12) + UP * k.up
    return p, aim(p, a, -k.x * s, 0.14, fov), fov
end
local function choose(kind, a, b)
    local k = KINDS[kind]
    if not k then error("unknown shot '" .. kind .. "'. Available: over, medium, close, two, wide", 0) end
    local best, low
    for more = 0, 3 do
        local p, t, fov = place(kind, a, b, k, side, more)
        local see = if kind == "two" or kind == "wide" then { a, b } else { a }
        local bad = blocked(p, see) + more * 0.4
        if not low or bad < low then
            best, low = { pos = p, target = t, fov = fov, aperture = k.aperture, push = k.push or 0.07 }, bad
        end
        if bad < 0.5 then break end
    end
    return best, low
end

-- Gespräch beginnt: die Seite der Achse, auf der die Kamera schon ist und die frei ist
function C.begin(a, b)
    C.held, camera.held = true, true
    clock = 0
    local pa, pb = C.head(a), C.head(b)
    local right = vector.cross(norm(flat(pb - pa)), UP)
    side = if vector.dot(cam.pos - pa, right) >= 0 then 1 else -1
    local keep = side
    local _, here = choose("over", pa, pb)
    side = -keep
    local _, there = choose("over", pa, pb)
    side = if there + 0.9 < here then -keep else keep
    shot = nil
end
-- kind: over, medium, close, two, wide. blend: Sekunden weich hinüber statt Schnitt
function C.show(kind, a, b, blend, secs)
    if gone(a) or gone(b) then return end
    local ea, eb = C.head(a), C.head(b)
    local s, bad = choose(kind, ea, eb)
    if bad > 2.5 and kind ~= "medium" then
        local other, less = choose("medium", ea, eb)
        if less < bad then s = other end
    end
    s.kind, s.a, s.b, s.t, s.secs = kind, a, b, 0, math.max(secs or 5, 2)
    s.ha, s.hb = ea, eb
    if blend and blend > 0 then
        from = { pos = cam.pos, target = cam.target, fov = cam.fov, aperture = cam.aperture, t = 0, secs = blend }
        from.focus = cam.focus
    else
        from = nil
        cam:cut()
    end
    shot = s
end
function C.current() return shot end
function C.finish(blend)
    if not C.held then return end
    C.held, camera.held, shot, from = false, false, nil, nil
    cam.aperture, cam.roll = 0, 0
    camera.take_over(blend or 1.1)
end

on_tick(function(_, real)
    if not C.held or not shot then return end
    local s = shot
    clock += real
    s.t += real
    -- Langsam näher heran, solange die Einstellung steht
    local k = smooth(s.t / (s.secs * 1.6)) * s.push
    local a = if gone(s.a) then s.ha + (s.drift or v3()) else C.head(s.a)
    -- Kopfbewegungen folgt sie träge
    s.drift = (s.drift or v3()) + ((a - s.ha) - (s.drift or v3())) * (1 - math.exp(-2.5 * real))
    local pos, target = s.pos + s.drift * 0.6, s.target + s.drift
    pos = pos + (target - pos) * k
    local far = vector.magnitude(target - pos)
    local sway = 0.0035 * far
    local right = norm(vector.cross(target - pos, UP))
    target = target + right * breath(clock, 0) * sway + UP * breath(clock, 1.7) * sway * 0.8
    pos = pos + UP * breath(clock, 3.1) * 0.004
    local fov, ap, focus, roll = s.fov, s.aperture, vector.magnitude(a - pos), breath(clock, 5.2) * 0.12
    if from then
        from.t += real
        local q = smooth(from.t / from.secs)
        pos, target = from.pos + (pos - from.pos) * q, from.target + (target - from.target) * q
        fov, ap, focus = lerp(from.fov, fov, q), lerp(from.aperture, ap, q), lerp(from.focus, focus, q)
        if q >= 1 then from = nil end
    end
    cam.pos, cam.target, cam.fov, cam.roll = pos, target, fov, roll
    cam.aperture, cam.focus, cam.see_through = ap, focus, 0
end, 20)

return C
