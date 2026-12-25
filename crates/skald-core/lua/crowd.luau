-- Belebte Orte: Figuren laufen Wege ab, bleiben stehen, weichen einander aus.
-- crowd.walk(figur, { punkte = {v3…}, speed = 1.3, ring = true, start = 0.4, halt = { [3] = { secs = 4, clip = "winken"
-- } } })
local M = { list = {}, linse = 2.6, cell = 2.6 } -- linse: so viel Platz bleibt um die Kamera, 0 = keiner

-- Punkte zu einer weichen Kurve mit gleichmäßigen Schritten von etwa 0,4 m machen
local function curve(p, ring)
    local n, out = #p, {}
    local at = function(i) return if ring then p[(i - 1) % n + 1] else p[clamp(i, 1, n)] end
    local marks = {}
    for i = 1, if ring then n else n - 1 do
        local a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        marks[#out + 1] = i
        local k = math.max(1, math.ceil(dist(b, c) / 0.4))
        for j = 0, k - 1 do
            local t = j / k
            table.insert(
                out,
                (b * 2 + (c - a) * t + (a * 2 - b * 5 + c * 4 - d) * (t * t) + (b * 3 - a - c * 3 + d) * (t * t * t))
                    * 0.5
            )
        end
    end
    if not ring then
        marks[#out + 1] = n
        table.insert(out, p[n])
    end
    return out, marks
end

function M.walk(e, o)
    if not o.punkte or #o.punkte == 0 then error("crowd.walk needs `punkte` with at least one point", 2) end
    local pts, marks = curve(o.punkte, o.ring)
    local w = {
        e = e,
        pts = pts,
        marks = marks,
        speed = o.speed or 1.3,
        ring = o.ring,
        dir = o.dir or 1,
        halt = o.halt or {},
        side = o.side or rand(-0.35, 0.35),
        wait = 0,
        now = 0,
        ende = o.ende,
    }
    w.i = clamp(math.floor((o.start or 0) * #pts) + 1, 1, #pts)
    table.insert(M.list, w)
    local a, b = w.pts[w.i], M.next(w, 3)
    -- Ein Weg über eine Brücke nennt seine Höhe in y, sonst zählt das Gelände
    if o.start then e:teleport(v3(a.x, world:ground(a.x, a.z, a.y + 0.5), a.z), yaw_to(a, b)) end
    return w
end

function M.next(w, k)
    local i = w.i + k * w.dir
    return w.pts[if w.ring then (i - 1) % #w.pts + 1 else clamp(i, 1, #w.pts)]
end

function M.drop(e)
    for i, w in M.list do
        if w.e == e then
            table.remove(M.list, i)
            e.vel = v3()
            return
        end
    end
end

local function key(x, z) return x * 1048576 + z end

local function places()
    local seen = { pos = {}, cells = {} }
    for k, w in M.list do
        if not w.e.alive then continue end
        local p = w.e.pos
        local at = key(p.x // M.cell, p.z // M.cell)
        if at ~= at then continue end
        seen.pos[k] = p
        local cell = seen.cells[at]
        if cell then
            table.insert(cell, k)
        else
            seen.cells[at] = { k }
        end
    end
    return seen
end

local function near(seen, p)
    local all = {}
    local x, z = p.x // M.cell, p.z // M.cell
    if x - x ~= 0 or z - z ~= 0 then return all end
    for i = x - 1, x + 1 do
        for j = z - 1, z + 1 do
            local cell = seen.cells[key(i, j)]
            if cell then table.move(cell, 1, #cell, #all + 1, all) end
        end
    end
    table.sort(all)
    return all
end

function M.update(dt)
    for k = #M.list, 1, -1 do
        if not M.list[k].e.alive then table.remove(M.list, k) end
    end
    local seen = nil
    for _, w in M.list do
        local e = w.e
        if not e.alive then continue end
        local p = e.pos
        -- Weiterrücken, sobald der nächste Punkt erreicht ist
        for _ = 1, 4 do
            if dist(p, w.pts[w.i]) > 0.75 then break end
            local m = w.marks[w.i]
            if m and w.halt[m] and w.last ~= m then
                w.wait, w.last = w.halt[m].secs or 3, m
                if w.halt[m].clip then e:play(w.halt[m].clip, { fade = 0.4 }) end
                if w.halt[m].blick then e:look(w.halt[m].blick) end
                break
            end
            local n = w.i + w.dir
            if w.ring then
                w.i = (n - 1) % #w.pts + 1
            elseif n < 1 or n > #w.pts then
                if w.ende then
                    w.ende(w)
                    seen = nil
                end
                -- Wer am Ende seines Weges verschwindet, geht nicht weiter
                if not e.alive then break end
                w.dir, w.last = -w.dir, nil
            else
                w.i = n
            end
            if m and m ~= w.last then w.last = nil end
        end
        if not e.alive then continue end
        if w.wait > 0 then
            w.wait -= dt
            e.vel = v3()
            if w.wait <= 0 then
                e:look(nil)
                w.i = clamp(w.i + w.dir, 1, #w.pts)
            end
            continue
        end
        local goal = M.next(w, 2)
        local to = flat(goal - p)
        local way = vector.normalize(to + v3(0.0001, 0, 0))
        local right = v3(-way.z, 0, way.x)
        way = vector.normalize(way + right * clamp(w.side - vector.dot(p - goal, right), -0.5, 0.5) * 0.35)
        -- Entgegenkommenden rechts ausweichen, hinter Langsameren zurückbleiben
        local speed = w.speed
        seen = seen or places()
        for _, k in near(seen, p) do
            local o = M.list[k]
            if o == w then continue end
            local d = flat(seen.pos[k] - p)
            local l = vector.magnitude(d)
            if l < 2.6 and l > 0.01 then
                local ahead = vector.dot(d / l, way)
                if ahead > 0.35 then
                    way = vector.normalize(way + right * (0.55 * (1 - l / 2.6)))
                    if l < 1.3 and vector.dot(o.e.vel, way) > 0 then
                        speed = math.min(speed, vector.magnitude(o.e.vel) * 0.85)
                    end
                end
            end
        end
        -- Der Kamera nicht ins Bild treten
        if M.linse > 0 and math.abs(cam.pos.y - p.y - 1.4) < 2.2 then
            local d = flat(p - cam.pos)
            local l = vector.magnitude(d)
            if l < M.linse * 1.8 and l > 0.01 then
                local s = if vector.dot(d, right) >= 0 then 1 else -1
                way = vector.normalize(way + (right * s * 0.7 + d / l * 0.8) * clamp(1.8 - l / M.linse, 0, 1.2))
            end
        end
        w.now = damp(w.now, speed, 3, dt)
        turn(e, yaw_to(p, p + way), 150, dt)
        e.vel = dir_of(e.yaw) * w.now
    end
end

return M
