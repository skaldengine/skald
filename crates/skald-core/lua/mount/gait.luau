-- Reittiere am Boden: Es hat Schwung, wird in engen Bögen und an Hängen langsamer, springt über Hindernisse und
-- verweigert vor Wänden und Abgründen. Gehört zu skald/mount.
local G = {}
local STRIDE = 0.75 -- so weit liegen die Stellen auseinander, an denen es den Boden vor sich prüft

local function floor(p, y) return world:ground(p.x, p.z, y) end

-- Oberkante dessen, was der Strahl traf. nil: höher, als es springt
local function top(h, hit, d, low, high)
    local best = low
    for _, k in { 0.04, 0.15, 0.32 } do
        local p = hit.pos + d * k
        best = math.max(best, floor(p, low + high + 0.2))
    end
    if best - low > 0.15 then return best - low end
    -- Von oben war nichts zu finden: eine dünne Stange oder eine hohe Wand
    local over = world:ray(h.e.pos + UP * (high + 0.2), d, hit.dist + 1.2)
    return if over then nil else high * 0.85
end

-- Was steht in Richtung `d` bis `look` Meter im Weg? nil, oder { kind, far } mit kind = "jump" (rise), "gap" (wide),
-- "drop" (deep), "water" oder "wall"
function G.ahead(h, d, look)
    local e, o = h.e, h.o
    local p, high = e.pos, o.high
    local old = floor(p, p.y + 0.4)
    local rise = clamp((floor(p + d * look * 0.5, p.y + 1.5) - old) / (look * 0.5), -0.7, 0.7)
    -- Knapp über dem, was es noch als Stufe nimmt
    local eye = p + UP * 0.37 * e.scale
    local hit = world:ray(eye, vector.normalize(d + UP * rise), look)
    local near = if hit and hit.normal.y < 0.6 then hit.dist else math.huge
    local x = STRIDE
    while x <= math.min(look, near) do
        local q = p + d * x
        local y = floor(q, old + 1)
        local deep = not e.swims and world:water(q.x, q.z, y)
        if deep and deep.depth > o.wade then return { kind = "water", far = x } end
        if old - y > o.drop then
            local pool = e.swims and world:water(q.x, q.z, y)
            if pool and pool.depth > o.wade and old - pool.y < 3 then return nil end
            for w = STRIDE, 6, STRIDE do
                if floor(q + d * w, old + 1) > old - 0.7 then
                    return { kind = "gap", far = x - STRIDE * 0.5, wide = w + STRIDE * 0.5 }
                end
            end
            return { kind = "drop", far = x - STRIDE * 0.5, deep = old - y }
        end
        old, x = y, x + STRIDE
    end
    if near == math.huge then return nil end
    local up = top(h, hit, d, old, high)
    if up and up <= high then return { kind = "jump", far = near, rise = up } end
    return { kind = "wall", far = near }
end

-- Absprung mit `up` m/s nach oben
local function leap(h, up)
    h.e.jump, h.s.hop, h.s.air = up, 0, 0.001
    h:tell("jump", { speed = h.s.speed })
end
local function lift(h, high) return math.sqrt(2 * h.e.gravity * high) end

-- Vor einem Hindernis: springen, darauf zu laufen oder anhalten. Gibt das neue Wunschtempo zurück
local function meet(h, b, want, urged)
    local s, o, g = h.s, h.o, h.e.gravity
    local dares = urged and (o.auto or s.hop > 0) and not h.e.swimming
    if dares and b.kind == "jump" then
        -- Schnell genug für diese Höhe? Der höchste Punkt liegt über dem Hindernis
        local up, need = lift(h, b.rise + 0.3), 1.6 + b.rise * 2.2
        if s.speed >= need * 0.95 then
            if b.far <= math.max(s.speed * up / g, 1.1) then leap(h, up) end
            return math.max(want, need)
        elseif b.far > 2.5 then
            return math.max(want, need)
        end
    elseif dares and b.kind == "gap" then
        local up = clamp(g * (b.wide + 1) / (2 * math.max(s.speed, 1)), 2.5, lift(h, o.high))
        if s.speed * 2 * up / g > b.wide + 0.5 then
            if b.far <= 0.9 then leap(h, up) end
            return math.max(want, s.speed)
        end
    elseif b.kind == "drop" and s.hop > 0 and urged and b.deep < o.leap then
        if b.far <= 1 then leap(h, lift(h, 0.4)) end
        return want
    end
    local most = math.sqrt(2 * o.brake * math.max(b.far - o.long, 0))
    if most < want and s.speed > 3 and not s.balked and most < s.speed + 1 then
        s.balked = true
        h:tell("refuse", { by = b.kind })
    end
    return math.min(want, most)
end

-- So schnell will sein Reiter
local function pace(h, push, c, dt)
    local s, o = h.s, h.o
    if c.rein then
        s.hold = clamp(s.hold + c.rein.y * o.trot * dt, 0, if c.sprint then o.gallop else o.canter)
        return s.hold
    end
    if push < 0.1 then return 0 end
    if c.walk then return o.walk * push end
    if c.sprint then return if s.spent then o.canter else o.gallop end
    return if push < 0.6 then o.walk * (0.4 + push) else o.trot
end
function G.breathe(h, hard, dt)
    local s, o = h.s, h.o
    s.wind = clamp(s.wind + (if hard then -dt / o.wind else dt / o.rest), 0, 1)
    if s.wind <= 0 and not s.spent then
        s.spent = true
        h:tell("tired")
    elseif s.wind > 0.35 then
        s.spent = false
    end
end

-- Kam es wirklich voran? Wer im Galopp gegen etwas prallt, wird gestoppt
local function bumped(h, dt)
    local s, e = h.s, h.e
    local gone = if s.was then vector.magnitude(flat(e.pos - s.was)) / dt else s.speed
    s.was = e.pos
    s.stuck = if s.speed > 1.5 and gone < s.speed * 0.3 then s.stuck + dt else 0
    if s.stuck < 0.07 then return end
    local speed = s.speed
    s.speed, s.stuck = gone, 0
    if speed > h.o.crash then h:crash(speed) end
end

-- way: Richtung in der Welt, Länge 0 bis 1. c = { sprint, walk, jump, rein = { x, y } }
function G.go(h, way, dt, c)
    local e, s, o = h.e, h.s, h.o
    local d = dir_of(e.yaw)
    s.hop = math.max(s.hop - dt, 0)
    if c.jump then s.hop = 1 end
    if not e.grounded then
        s.air += dt
        s.bend = damp(s.bend, 0, 3, dt)
        e.yaw += s.bend * dt
        e.vel, s.was = d * s.speed, e.pos
        return
    end
    if s.air > 0.2 then h:tell("land", { speed = s.speed, air = s.air }) end
    s.air = 0
    bumped(h, dt)

    local size = if c.rein then math.abs(c.rein.x) else vector.magnitude(flat(way))
    local push = math.min(size, 1)
    local want = pace(h, push, c, dt)
    local off = 0
    if c.rein then
        off = -c.rein.x * 60
    elseif push >= 0.1 then
        off = wrap(yaw_to(v3(), way) - e.yaw)
    end
    -- Bergauf kostet es Kraft, steil bergab geht es vorsichtig
    local grade = (floor(e.pos + d * 1.6, e.pos.y + 1.2) - floor(e.pos - d, e.pos.y + 1.2)) / 2.6
    want *= if grade > 0 then clamp(1.05 - grade * 1.1, 0.3, 1) else clamp(1.25 + grade * 1.3, 0.4, 1)
    if e.swimming then want = math.min(want, o.swim) end
    local turned = math.abs(off)
    if turned > 110 then
        want = math.min(want, o.walk)
    elseif turned > 50 then
        want *= 0.6
    end
    -- Je schneller, desto weiter der Bogen
    local rate = math.min(o.turn, math.deg(o.agile / math.max(s.speed, 0.5)))
    if e.swimming then rate *= 0.6 end
    s.bend = damp(s.bend, clamp(off * 3, -rate, rate), 5, dt)

    local urged = want > 0.2
    local b = (urged or s.speed > 0.4) and G.ahead(h, d, 1.6 + o.long + s.speed * s.speed / (2 * o.brake)) or nil
    if b then
        want = meet(h, b, want, urged)
    else
        s.balked = false
        if s.hop > 0 and not e.swimming then
            if s.speed > 1.5 then
                leap(h, lift(h, o.high * 0.5))
            else
                s.hop = 0
                if not e.winged then h:rear() end
            end
        end
    end
    -- Zügel lang heißt auslaufen, ein Hindernis heißt bremsen
    local slow = if b or not urged then o.brake else o.brake * 0.6
    s.speed += clamp(want - s.speed, -slow * dt, o.push * dt)
    if want <= 0 and s.speed < 0.05 then s.speed = 0 end
    G.breathe(h, s.speed > o.canter * 1.08, dt)
    e.yaw += s.bend * dt
    e.vel = dir_of(e.yaw) * s.speed
end

return G
