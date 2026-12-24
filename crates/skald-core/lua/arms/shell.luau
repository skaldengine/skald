-- Fliegende Geschosse: Granaten, Bolzen, Wurfmesser. Abprallen, Zünder, Bremsen, Treffer auf Körper und Wände.
local M = { list = {} }

-- o: { from, dir, desc = Tabelle [shot], by = Ding, skip = Dinge, speed, fuse, over(shell, hit), touch(shell, hit) }
-- `over` kommt einmal am Ende, `hit` fehlt, wenn der Zünder abgelaufen ist
function M.throw(o)
    local d = o.desc
    local s = {
        desc = d, pos = o.from, vel = o.dir * (o.speed or d.speed), t = 0, by = o.by, skip = o.skip or {},
        over = o.over, touch = o.touch, data = o.data, fuse = o.fuse or d.fuse, life = o.life or 8,
    }
    if d.model ~= "" then
        s.e = world:spawn({ model = d.model, pos = o.from, scale = d.scale, rt = true })
        s.turn = o.turn or 0
    end
    table.insert(M.list, s)
    return s
end
local function show(s, dt)
    local e = s.e
    if not e or not e.alive then return end
    e.pos = s.pos
    local v = vector.magnitude(s.vel)
    if v < 0.1 then return end
    if s.desc.spin ~= 0 then
        s.turn = (s.turn + s.desc.spin * 360 * dt * math.min(v / 8, 1)) % 360
        e:rotate(math.deg(math.atan2(-s.vel.x, -s.vel.z)), s.turn, s.turn * 0.37)
    else
        e:rotate(math.deg(math.atan2(-s.vel.x, -s.vel.z)), math.deg(math.asin(clamp(s.vel.y / v, -1, 1))))
    end
end
function M.stop(s)
    s.gone = true
    if s.e then s.e:remove() end
end
local function finish(s, hit)
    if s.gone then return end
    if s.over then s.over(s, hit) end
    M.stop(s)
end

local function fly(s, dt)
    local d = s.desc
    s.t += dt
    if (s.fuse > 0 and s.t >= s.fuse) or s.t > s.life then
        finish(s, nil)
        return
    end
    if s.rest then return end
    s.vel -= v3(0, d.gravity * dt, 0)
    if d.drag > 0 then s.vel *= math.exp(-d.drag * dt) end
    local left = dt
    for _ = 1, 3 do
        local v = vector.magnitude(s.vel)
        if v < 0.01 or left <= 0 then break end
        local way, dir = v * left, s.vel / v
        local hits = world:shoot({
            from = s.pos, dir = dir, range = way + d.radius, by = s.by, skip = s.skip, width = d.radius,
        })
        local h = hits[1]
        if not h then
            s.pos += dir * way
            break
        end
        local free = math.max(h.dist - d.radius, 0)
        s.pos += dir * math.min(free, way)
        if h.zone then
            if s.touch then s.touch(s, h) end
            if d.bounce <= 0 or s.fuse <= 0 then
                finish(s, h)
                return
            end
            -- Von Körpern prallt es kaum ab
            s.vel = (s.vel - h.normal * (2 * vector.dot(s.vel, h.normal))) * 0.15
            break
        end
        if d.bounce <= 0 then
            finish(s, h)
            return
        end
        local into = vector.dot(s.vel, h.normal)
        if into >= 0 then
            s.pos += dir * (way - free)
            break
        end
        local along = s.vel - h.normal * into
        s.vel = along * (1 - (1 - d.bounce) * 0.45) - h.normal * (into * d.bounce)
        s.pos += h.normal * 0.004
        if s.touch then s.touch(s, h, -into) end
        left -= free / v
        if h.normal.y > 0.6 and math.abs(into) < 0.9 then
            -- Liegt und rollt noch ein wenig aus
            s.vel = flat(along) * math.exp(-5 * dt)
            if vector.magnitude(s.vel) < 0.25 then
                s.rest = s.fuse > 0
                if not s.rest then
                    finish(s, h)
                    return
                end
            end
            break
        end
    end
    show(s, dt)
end
function M.update(dt)
    if dt <= 0 then return end
    for _, s in table.clone(M.list) do
        if not s.gone then fly(s, dt) end
    end
    for i = #M.list, 1, -1 do
        if M.list[i].gone then table.remove(M.list, i) end
    end
end
function M.clear()
    for _, s in M.list do
        M.stop(s)
    end
    M.list = {}
end
-- Wohin ein Wurf fliegt, ohne ihn zu werfen: Punkte bis zum ersten Aufprall
function M.path(from, dir, d, secs, by)
    local out, p, v = { from }, from, dir * d.speed
    for _ = 1, math.ceil((secs or 2) / 0.05) do
        v -= v3(0, d.gravity * 0.05, 0)
        if d.drag > 0 then v *= math.exp(-d.drag * 0.05) end
        local len = vector.magnitude(v) * 0.05
        local h = world:ray(p, v, len)
        if h then
            table.insert(out, h.pos)
            return out, h
        end
        p += v * 0.05
        table.insert(out, p)
    end
    return out, nil
end

return M
