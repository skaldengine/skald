-- Verfolgerkamera mit Zielerfassung, Kollision und weichen Übergängen zu Kamerafahrten.
local C = { yaw = 0, pitch = 12, dist = 4.2, height = 1.45, side = 0.35, fov = 52, blend = 1, low = -25, high = 62 }
C.pos, C.target = cam.pos, cam.target
local from = nil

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

-- Von der jetzigen Ansicht in `s` Sekunden weich in die Verfolgung übergehen
function C.take_over(s)
    from = { pos = cam.pos, target = cam.target, fov = cam.fov, roll = cam.roll, t = 0, s = s or 1.2 }
end

-- e: Figur, lock: anvisiertes Ding oder nil
function C.follow(e, lock, dt)
    -- Ein Gespräch oder eine Zwischenszene hat die Kamera
    if C.held or not e.alive then return end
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
    local fov, roll = C.fov, 0
    if from then
        from.t += dt
        local q = smooth(from.t / from.s)
        pos, aim = from.pos + (pos - from.pos) * q, from.target + (aim - from.target) * q
        fov, roll = lerp(from.fov, fov, q), lerp(from.roll, 0, q)
        if q >= 1 then from = nil end
    end
    cam.pos, cam.target, cam.fov, cam.roll = pos, aim, fov, roll
    cam.focus = vector.magnitude(head - pos)
    cam.see_through = cam.focus
end

-- Fahrt so weit um `mid` drehen, bis nichts mehr zwischen Kamera und Geschehen steht.
local function open_view(p0, p1, mid)
    local best, low = 0, math.huge
    local turn = function(p, a)
        local d, c, s = p - mid, math.cos(a), math.sin(a)
        return mid + v3(d.x * c + d.z * s, d.y, d.z * c - d.x * s)
    end
    for i = 0, 17 do
        local a = math.rad((if i % 2 == 0 then 1 else -1) * math.ceil(i / 2) * 20)
        local bad = i * 0.02
        for _, k in { 0, 0.5, 1 } do
            local p = turn(p0 + (p1 - p0) * k, a)
            local side = vector.normalize(vector.cross(UP, p - mid))
            for _, o in { v3(), side * 0.8, side * -0.8, UP * -0.7 } do
                local to = p + o * 0.35 - (mid + o)
                if world:ray(mid + o, to, vector.magnitude(to)) then
                    bad += 1
                end
            end
        end
        if bad < low then
            best, low = a, bad
        end
    end
    return turn(p0, best), turn(p1, best)
end

-- Kamerafahrt: shot{ from=, to=, look=, look_to=, fov=, fov_to=, time=, cut=true, clear=true }. In go() benutzen.
-- clear dreht die Fahrt um das Blickziel, falls dort etwas im Weg steht: für Szenen, deren Ort der Spieler bestimmt.
function C.shot(s)
    if s.cut ~= false and not s.blend then cam:cut() end
    cam.see_through = 0
    local p0, p1 = s.from or cam.pos, s.to or s.from or cam.pos
    local l0 = s.look
    local l1 = s.look_to or s.look
    local f0, f1 = s.fov or cam.fov, s.fov_to or s.fov or cam.fov
    local last = {} -- wo ein Ding zuletzt war, falls es während der Fahrt verschwindet
    local at = function(l)
        if type(l) == "function" then return l() end
        if type(l) ~= "userdata" then return l end
        if l.alive then last[l] = l.pos + UP * 1.5 * l.scale end
        return last[l] or cam.target
    end
    if s.clear then
        p0, p1 = open_view(p0, p1, at(l0))
    end
    local t = 0
    local start = { pos = cam.pos, target = cam.target, fov = cam.fov }
    repeat
        local k = if s.linear then t / s.time else smooth(t / s.time)
        cam.pos = p0 + (p1 - p0) * k
        local a, b = at(l0), at(l1)
        cam.target = a + (b - a) * k
        cam.fov = lerp(f0, f1, k)
        -- Weich aus dem Spiel heraus
        if s.blend and t < s.blend then
            local q = smooth(t / s.blend)
            cam.pos = start.pos + (cam.pos - start.pos) * q
            cam.target = start.target + (cam.target - start.target) * q
            cam.fov = lerp(start.fov, cam.fov, q)
        end
        cam.roll = s.roll or 0
        cam.aperture = s.aperture or 0
        cam.focus = if s.pull
            then s.pull(t)
            else vector.magnitude((if s.focus then at(s.focus) else cam.target) - cam.pos)
        t += wait_real(0)
    until t >= s.time or C.skip
    cam.aperture = 0
end

-- Glatte Kurve durch Werte zu festen Zeiten (natürlicher kubischer Spline): kein Ruck, weder im Tempo noch in der
-- Beschleunigung
local function spline(t, y)
    local n = #t
    if n < 2 then
        return function() return y[1] end
    end
    local m, c, d = table.create(n, y[1] * 0), {}, {}
    c[1], d[1] = 0, y[1] * 0
    for i = 2, n - 1 do
        local a, b = t[i] - t[i - 1], t[i + 1] - t[i]
        local r = ((y[i + 1] - y[i]) / b - (y[i] - y[i - 1]) / a) * 6
        local k = 2 * (a + b) - a * c[i - 1]
        c[i], d[i] = b / k, (r - d[i - 1] * a) / k
    end
    for i = n - 1, 2, -1 do
        m[i] = d[i] - m[i + 1] * c[i]
    end
    return function(x)
        x = clamp(x, t[1], t[n])
        local i = 1
        while i < n - 1 and x > t[i + 1] do
            i += 1
        end
        local h = t[i + 1] - t[i]
        local a, b = (t[i + 1] - x) / h, (x - t[i]) / h
        return y[i] * a + y[i + 1] * b + (m[i] * (a * a * a - a) + m[i + 1] * (b * b * b - b)) * (h * h / 6)
    end
end

local function track(keys, name, make)
    local t, y = {}, {}
    for _, k in keys do
        if k[name] then
            table.insert(t, k.t)
            table.insert(y, make(k[name]))
        end
    end
    return if #t > 0 then spline(t, y) else nil
end

-- Nennt b etwas nicht, bleibt es wie in a
local function mix(a, b, k)
    if b == nil then return a end
    if type(a) == "number" then return a + (b - a) * k end
    if type(a) ~= "table" then return if k < 1 then a else b end
    local o = {}
    for i, v in a do
        o[i] = mix(v, b[i], k)
    end
    return o
end

-- Der jetzige Blick als erster Punkt eines Flugs. Der Blickpunkt liegt so weit weg wie beim ersten gegebenen Punkt
local function from_here(keys)
    local first = keys[1]
    local far = 10
    if first.pos and first.look then
        local p, l = first.pos, first.look
        far = if type(p) == "table" then dist(v3(p[1], p[2], p[3]), v3(l[1], l[2], l[3])) else dist(p, l)
    end
    local look = cam.pos + vector.normalize(cam.target - cam.pos) * far
    local all = { { t = 0, pos = cam.pos, look = look, fov = cam.fov, roll = cam.roll } }
    for _, k in keys do
        table.insert(all, k)
    end
    return all
end

-- Flug durch viele Punkte: fly({ { t = 0, pos = {x,y,z}, look = {x,y,z}, fov = 50, env = { fog = 0.01 }, event = "name"
-- }, … }). In go() benutzen.
-- Jeder Wert läuft weich zwischen den Punkten, die ihn nennen. on(name) wird bei event gerufen.
-- fly(keys, { cut = false }) mit einem ersten Punkt nach t = 0 fliegt vom jetzigen Blick los. Zurück: C.take_over(s)
function C.fly(keys, o)
    o = o or {}
    if o.cut == false and keys[1].t > 0 then keys = from_here(keys) end
    local vec = function(p) return if type(p) == "table" then v3(p[1], p[2], p[3]) else p end
    local num = function(v) return v end
    local pos, look, fov, roll, ap, focus =
        track(keys, "pos", vec),
        track(keys, "look", vec),
        track(keys, "fov", num),
        track(keys, "roll", num),
        track(keys, "aperture", num),
        track(keys, "focus", num)
    local env = {}
    for _, k in keys do
        for n, v in k.env or {} do
            env[n] = env[n] or { { t = 0, v = world.env[n] } }
            if k.t <= 0 then
                env[n][1].v = mix(env[n][1].v, v, 1)
            else
                table.insert(env[n], { t = k.t, v = v })
            end
        end
    end
    if o.cut ~= false then cam:cut() end
    cam.see_through = 0
    local t, last, stop_at = o.start or 0, -1, keys[#keys].t
    repeat
        C.time = t
        cam.pos = pos(t)
        cam.target = if look then look(t) else pos(t + 1)
        if fov then cam.fov = fov(t) end
        cam.roll = if roll then roll(t) else 0
        cam.aperture = if ap then math.max(ap(t), 0) else 0
        cam.focus = if focus then focus(t) else vector.magnitude(cam.target - cam.pos)
        for n, l in env do
            local i = 1
            while i < #l and t >= l[i + 1].t do
                i += 1
            end
            local a, b = l[i], l[i + 1]
            world.env[n] = if b then mix(a.v, b.v, smooth((t - a.t) / (b.t - a.t))) else a.v
        end
        for _, k in keys do
            if k.t > last and k.t <= t then
                if k.event then emit(k.event, k) end
                if k.mood then world:mood(k.mood, k.mood_time) end
            end
        end
        last = t
        t += wait_real(0)
    until t >= stop_at or C.skip
    cam.aperture = 0
end

return C
