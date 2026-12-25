local M = {}

function M.now()
    return {
        pos = cam.pos, target = cam.target, fov = cam.fov, roll = cam.roll,
        aperture = cam.aperture, focus = cam.focus, sway = cam.sway,
    }
end
function M.show(p)
    cam.pos, cam.target, cam.fov, cam.roll = p.pos, p.target, p.fov, p.roll
    if p.aperture then cam.aperture = p.aperture end
    if p.focus then cam.focus = p.focus end
    if p.sway then cam.sway = p.sway end
end
function M.pull(a, b, k) return 1 / lerp(1 / math.max(a, 0.02), 1 / math.max(b, 0.02), k) end

function M.mix(a, b, q)
    if q >= 1 then return b end
    local p, dir = table.clone(b), a.target - a.pos
    local far, own = vector.magnitude(b.target - b.pos), vector.magnitude(dir)
    local aim = if own > 0.001 then a.pos + dir * (math.max(far, 0.5) / own) else a.target
    p.pos, p.target = lerp(a.pos, b.pos, q), lerp(aim, b.target, q)
    p.fov, p.roll = lerp(a.fov, b.fov, q), lerp(a.roll or 0, b.roll or 0, q)
    if a.aperture then p.aperture = lerp(a.aperture, b.aperture or a.rest or a.aperture, q) end
    if a.focus and b.focus then p.focus = M.pull(a.focus, b.focus, q) end
    if a.sway then p.sway = lerp(a.sway, b.sway or 0, q) end
    return p
end
function M.back(from, p, dt)
    from.t += dt
    local q = smooth(from.t / math.max(from.s, 0.001))
    local m = M.mix(from, p, q)
    if q >= 1 then
        m = table.clone(p)
        m.aperture = p.aperture or from.rest or from.aperture
        if from.sway then m.sway = p.sway or 0 end
    end
    return m, q >= 1
end

function M.spline(t, y)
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
                if world:ray(mid + o, to, vector.magnitude(to)) then bad += 1 end
            end
        end
        if bad < low then
            best, low = a, bad
        end
    end
    return turn(p0, best), turn(p1, best)
end

function M.line(s)
    local p0, p1 = s.from or cam.pos, s.to or s.from or cam.pos
    local l0, l1 = s.look, s.look_to or s.look
    local f0, f1 = s.fov or cam.fov, s.fov_to or s.fov or cam.fov
    local last = {}
    local at = function(l)
        if type(l) == "function" then return l() end
        if type(l) ~= "userdata" then return l end
        if l.alive then last[l] = l.pos + UP * 1.5 * l.scale end
        return last[l] or cam.target
    end
    if s.clear then
        p0, p1 = open_view(p0, p1, at(l0))
    end
    return {
        secs = s.time,
        at = function(t)
            local k = if s.linear then t / s.time else smooth(t / s.time)
            local a, b, pos = at(l0), at(l1), p0 + (p1 - p0) * k
            local target = a + (b - a) * k
            local ring = if s.focus then at(s.focus) else target
            return {
                pos = pos, target = target, fov = lerp(f0, f1, k), roll = s.roll or 0, aperture = s.aperture or 0,
                focus = if s.pull then s.pull(t, pos) else vector.magnitude(ring - pos),
            }
        end,
    }
end

local function track(keys, name, make)
    local t, y = {}, {}
    for _, k in keys do
        if k[name] then
            table.insert(t, k.t)
            table.insert(y, make(k[name]))
        end
    end
    return if #t > 0 then M.spline(t, y) else nil
end
local function vec(p) return if type(p) == "table" then v3(p[1], p[2], p[3]) else p end
local function num(v) return v end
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
local function stay(v, to) return if type(v) == "table" then to(vec(v)) else v end
local function chase(keys, name, find, blend, to)
    local list, moves = {}, false
    for _, k in keys do
        local v = k[name]
        if v ~= nil then
            local far = type(v) == "string" or type(v) == "function" or (name == "focus" and type(v) ~= "number")
            moves = moves or far
            local f = if type(v) == "string" then find(v, k[name .. "_off"]) else v
            table.insert(list, { t = k.t, at = if type(f) == "function" then f else function() return stay(f, to) end })
        end
    end
    if not moves then return nil end
    return function(t, pos)
        local i = 1
        while list[i + 1] and t >= list[i + 1].t do
            i += 1
        end
        local a, b = list[i], list[i + 1]
        if not b or t <= a.t then return blend(a.at(), nil, 0, pos) end
        return blend(a.at(), b.at(), smooth((t - a.t) / (b.t - a.t)), pos)
    end
end
local function between(a, b, k) return if b then a + (b - a) * k else a end
local function sharp(a, b, k, pos)
    local far = function(v) return if type(v) == "number" then v else vector.magnitude(v - pos) end
    return if b then M.pull(far(a), far(b), k) else far(a)
end

local function from_here(keys)
    local first, far = keys[1], 10
    if first.pos and first.look and type(first.look) ~= "string" then far = dist(vec(first.pos), vec(first.look)) end
    local look = cam.pos + vector.normalize(cam.target - cam.pos) * far
    local all = { { t = 0, pos = cam.pos, look = look, fov = cam.fov, roll = cam.roll } }
    for _, k in keys do
        table.insert(all, k)
    end
    return all
end
function M.flight(keys, o)
    if o.cut == false and keys[1].t > 0 then keys = from_here(keys) end
    local to = o.to or function(p) return p end
    local pos, look, fov, roll = track(keys, "pos", vec), nil, track(keys, "fov", num), track(keys, "roll", num)
    local ap, sway = track(keys, "aperture", num), track(keys, "handheld", num)
    local eye = chase(keys, "look", o.find, between, to)
    local ring = chase(keys, "focus", o.find, sharp, to)
    if not eye then look = track(keys, "look", vec) end
    local focus = if ring then nil else track(keys, "focus", num)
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
    return {
        secs = keys[#keys].t,
        at = function(t)
            local p = to(pos(t))
            local target = if eye then eye(t, p) else to(if look then look(t) else pos(t + 1))
            local far = vector.magnitude(target - p)
            return {
                pos = p, target = target, fov = if fov then fov(t) else cam.fov, roll = if roll then roll(t) else 0,
                aperture = if ap then math.max(ap(t), 0) else 0,
                focus = if ring then ring(t, p) elseif focus then focus(t) else far,
                sway = if sway then math.max(sway(t), 0) else nil,
            }
        end,
        side = function(t, last)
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
                    if k.shake then cam:shake(k.shake) end
                end
            end
        end,
    }
end

return M
