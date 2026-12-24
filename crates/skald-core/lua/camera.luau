-- Verfolgerkamera mit Zielerfassung, Kollision und weichen Übergängen zu Kamerafahrten.
local moves = require("skald/camera/moves")
local C = { yaw = 0, pitch = 12, dist = 4.2, height = 1.45, side = 0.35, fov = 52, blend = 1, low = -25, high = 62 }
C.pos, C.target = cam.pos, cam.target
-- Übergaben, die auch die Ansichten aus skald/view abholen: `from` das Bild, von dem es weich zurück ins Spiel geht,
-- `fresh` ein Schnitt, `turn` wohin die Ansicht danach blickt: { yaw, pitch } oder "hero"
C.from, C.fresh, C.turn = nil, false, nil

-- Nahtlos aus einer anderen Szene gekommen: genau dort weitermachen, wo die Kamera gerade steht
if world.arrival or world.restored then
    local back = cam.pos - cam.target
    local far = vector.magnitude(back)
    if far > 0.01 then
        back = back / far
        C.yaw, C.pitch = yaw_to(v3(), -back), math.deg(math.asin(clamp(back.y, -1, 1)))
        C.smooth, C.now = cam.target + back * 3, math.max(far - 3, 0.6)
        C.fov = cam.fov
    end
end

-- Von der jetzigen Ansicht in `s` Sekunden weich in die Verfolgung übergehen. rest: Blende danach, sonst 0
function C.take_over(s, rest)
    C.from = moves.now()
    C.from.t, C.from.s, C.from.rest = 0, s or 1.2, rest or 0
    C.fresh = false
end
-- Wohin die Kamera des Spiels danach blickt: "shot" wie das Bild jetzt, "hero" wohin die Figur schaut
function C.face(how)
    if how == "hero" then
        C.turn = how
    elseif how == "shot" then
        local d = vector.normalize(cam.target - cam.pos)
        C.turn = { yaw_to(v3(), d), -math.deg(math.asin(clamp(d.y, -1, 1))) }
    end
end
-- Der Blick, den `face` verlangt hat, einmal: yaw, pitch. e: die Figur
function C.turned(e)
    local w = C.turn
    C.turn = nil
    if type(w) == "table" then return w[1], w[2] end
    if w and type(e) == "userdata" and e.alive then return e.yaw, nil end
    return nil, nil
end

-- e: Figur, lock: anvisiertes Ding oder nil
function C.follow(e, lock, dt)
    -- Ein Gespräch oder eine Zwischenszene hat die Kamera
    if C.held or not e.alive then return end
    if C.turn then
        local yaw, pitch = C.turned(e)
        C.yaw, C.pitch = yaw or C.yaw, pitch or C.pitch
    end
    C.yaw = C.yaw - input.look_x
    C.pitch = clamp(C.pitch + input.look_y, C.low, C.high)
    -- `smooth_pos` federt Treppenstufen ab
    local head = e.smooth_pos + UP * C.height * e.scale
    local want = C.dist
    if lock and lock.alive then
        local d = dist(e.pos, lock.pos)
        local target_yaw = yaw_to(e.pos, lock.pos)
        C.yaw = C.yaw + wrap(target_yaw - C.yaw) * (1 - math.exp(-7 * dt))
        C.pitch = damp(C.pitch, 9 + clamp(5 - d, 0, 5) * 1.6, 4, dt)
        want = C.dist + clamp(d - 3, 0, 7) * 0.16
    end
    local r = math.rad(C.pitch)
    local back = dir_of(C.yaw) * -math.cos(r) + UP * math.sin(r)
    local right = vector.normalize(vector.cross(UP, back))
    local focus = head + right * C.side
    if lock and lock.alive then
        local l = lock.pos + UP * 1.5 * lock.scale
        focus = focus + (l - focus) * 0.16
    end
    -- Figur weich verfolgen: seitlich schnell, in der Höhe ruhig
    if not C.smooth or vector.magnitude(C.smooth - focus) > 6 then C.smooth = focus end
    local s = C.smooth
    local k, ky = 1 - math.exp(-14 * dt), 1 - math.exp(-6 * dt)
    C.smooth = v3(lerp(s.x, focus.x, k), lerp(s.y, focus.y, ky), lerp(s.z, focus.z, k))
    -- Hindernisse: näher heran, langsam wieder zurück
    local free = want
    for _, o in { v3(), right * 0.25, right * -0.25, UP * 0.2 } do
        local hit = world:ray(C.smooth + o, back, want + 0.3)
        if hit then free = math.min(free, math.max(hit.dist - 0.3, 0.6)) end
    end
    C.now = math.min(free, damp(C.now or want, free, if free < (C.now or want) then 30 else 3, dt))
    local pos = C.smooth + back * C.now
    local floor = world:ground(pos.x, pos.z) + 0.25
    if pos.y < floor then pos = v3(pos.x, floor, pos.z) end
    local aim = C.smooth - back * 3
    local p = { pos = pos, target = aim, fov = C.fov, roll = 0, focus = vector.magnitude(head - pos) }
    if C.from then
        local over
        p, over = moves.back(C.from, p, dt)
        if over then C.from = nil end
    end
    if C.fresh then
        C.fresh = false
        cam:cut()
    end
    moves.show(p)
    cam.see_through = p.focus
end

-- Kamerafahrt: shot{ from=, to=, look=, look_to=, fov=, fov_to=, time=, cut=true, clear=true }. In go() benutzen.
-- clear dreht die Fahrt um das Blickziel, falls dort etwas im Weg steht: für Szenen, deren Ort der Spieler bestimmt.
function C.shot(s)
    if s.cut ~= false and not s.blend then cam:cut() end
    cam.see_through = 0
    local f, start, t = moves.line(s), moves.now(), 0
    repeat
        local p = f.at(t)
        -- Weich aus dem Spiel heraus
        if s.blend and t < s.blend then p = moves.mix(start, p, smooth(t / s.blend)) end
        moves.show(p)
        t += wait_real(0)
    until t >= s.time or C.skip
    cam.aperture = 0
end

-- Flug durch viele Punkte: fly({ { t = 0, pos = {x,y,z}, look = {x,y,z}, fov = 50, env = { fog = 0.01 }, event = "name"
-- }, … }). In go() benutzen.
-- Jeder Wert läuft weich zwischen den Punkten, die ihn nennen. on(name) wird bei event gerufen.
-- fly(keys, { cut = false }) mit einem ersten Punkt nach t = 0 fliegt vom jetzigen Blick los. Zurück: C.take_over(s)
function C.fly(keys, o)
    o = o or {}
    local f = moves.flight(keys, o)
    if o.cut ~= false then cam:cut() end
    cam.see_through = 0
    local t, last = o.start or 0, -1
    repeat
        C.time = t
        moves.show(f.at(t))
        f.side(t, last)
        last = t
        t += wait_real(0)
    until t >= f.secs or C.skip
    cam.aperture = 0
end

return C
