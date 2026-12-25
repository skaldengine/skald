-- Wesen mit langem Körper (Drachen, Schlangen, Fische): folgen einer Bahn, der Leib zieht durch dieselbe Kurve nach und
-- schlängelt sich.
-- local w = creature.fly(wesen, { keys = { { 0, v3(…) }, { 4, v3(…) }, … }, wave = 1.6, length = 46 })
-- keys: { Sekunde, Ort des Kopfes }. Vor dem ersten Schlüssel wird gerade verlängert. w.t ist die Zeit auf der Bahn
-- (frei setzbar), w.s der Weg des Kopfes in Metern: M.at(w, w.s - 60) liegt sechzig Meter hinter ihm.
-- Ohne feste Bahn: local w = creature.trail(wesen, { length = 46 }), dann in jedem Bild creature.pull(w, kopf)
local M = { list = {} }

local function curve(keys)
    local n, P, S, T = #keys, {}, {}, {}
    local at = function(i)
        if i < 1 then
            return keys[1][2] * 2 - keys[2][2]
        elseif i > n then
            return keys[n][2] * 2 - keys[n - 1][2]
        end
        return keys[i][2]
    end
    local len, last = 0, nil
    for i = 1, n - 1 do
        local a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        local k = math.max(8, math.ceil(vector.magnitude(c - b) / 0.8))
        for j = 0, if i == n - 1 then k else k - 1 do
            local t = j / k
            local p = (
                b * 2
                + (c - a) * t
                + (a * 2 - b * 5 + c * 4 - d) * (t * t)
                + (b * 3 - a - c * 3 + d) * (t * t * t)
            ) * 0.5
            if last then
                len += vector.magnitude(p - last)
            end
            table.insert(P, p)
            table.insert(S, len)
            table.insert(T, lerp(keys[i][1], keys[i + 1][1], t))
            last = p
        end
    end
    return P, S, T
end

local function find(list, x)
    local a, b = 1, #list
    while b - a > 1 do
        local m = (a + b) // 2
        if list[m] <= x then
            a = m
        else
            b = m
        end
    end
    return a
end

-- Ort bei Bahnlänge s, vor dem Anfang und hinter dem Ende geradeaus
function M.at(w, s)
    local i = find(w.S, s)
    return lerp(w.P[i], w.P[i + 1], (s - w.S[i]) / math.max(w.S[i + 1] - w.S[i], 1e-4))
end

local function body(e, o)
    e.solid = false
    return {
        e = e,
        wave = o.wave or 1.4,
        length = o.length or 45,
        turns = o.turns or 2.2,
        legs = o.legs or {},
        jaw = o.jaw,
        bank = o.bank or 1,
        beat = o.beat or 1,
    }
end
function M.fly(e, o)
    if not o.keys or #o.keys < 2 then error("creature.fly needs `keys` with at least two places", 2) end
    local w = body(e, o)
    w.t = o.t or o.keys[1][1]
    w.P, w.S, w.T = curve(o.keys)
    table.insert(M.list, w)
    M.place(w)
    return w
end

-- Es liegt gerade hinter seinem Kopf und folgt ihm von da an überallhin. o: wie oben, dazu pos und yaw
function M.trail(e, o)
    o = o or {}
    local w = body(e, o)
    local head, back = o.pos or e.pos, dir_of(o.yaw or e.yaw) * -1
    w.P, w.S = {}, {}
    local far = w.length * 1.3
    for i = 0, 24 do
        table.insert(w.P, head + back * far * (1 - i / 24))
        table.insert(w.S, far * i / 24)
    end
    table.insert(M.list, w)
    M.place(w)
    return w
end
-- Der Kopf ist jetzt hier
function M.pull(w, head)
    local P, S = w.P, w.S
    local n = #P
    local last = vector.magnitude(head - P[n])
    if last < 1e-4 then return end
    -- Der letzte Punkt wandert mit, bis er weit genug vom vorletzten liegt
    if S[n] - S[n - 1] < 0.8 then
        P[n], S[n] = head, S[n - 1] + math.max(vector.magnitude(head - P[n - 1]), 1e-3)
    else
        table.insert(P, head)
        table.insert(S, S[n] + last)
    end
    -- Was weit hinter dem Schwanz liegt, braucht niemand mehr
    while #P > 8 and S[#S] - S[2] > w.length * 1.4 do
        table.remove(P, 1)
        table.remove(S, 1)
    end
end

function M.drop(e)
    for i, w in M.list do
        if w.e == e then
            table.remove(M.list, i)
            return
        end
    end
end

function M.place(w)
    local head = w.S[#w.S]
    if w.T then
        local i = find(w.T, w.t)
        head = lerp(w.S[i], w.S[i + 1], clamp((w.t - w.T[i]) / math.max(w.T[i + 1] - w.T[i], 1e-4), 0, 1))
    end
    w.s = head
    local n = 56
    local step = w.length * 1.12 / n
    local pts, ups = {}, {}
    local k = 2 * math.pi * w.turns / w.length
    for j = -1, n do
        local s = head - j * step
        local p, q, r = M.at(w, s), M.at(w, s + 2.5), M.at(w, s - 2.5)
        local d = vector.normalize(q - r)
        local side = vector.normalize(vector.cross(d, UP) + v3(1e-4, 0, 0))
        local top = vector.cross(side, d)
        -- Welle läuft vom Hals zum Schwanz durch, vorne ruhig, hinten weit
        local x = clamp(j / n, 0, 1)
        local a = w.wave * (0.18 + 0.82 * smooth(x * 2.4)) * (1 - 0.35 * x)
        local ph = s * k + time.now * w.beat
        table.insert(pts, p + side * (math.sin(ph) * a) + top * (math.cos(ph * 0.5 + 0.7) * a * 0.75))
        -- In Kurven legt sich der Leib hinein
        local bend = (q + r - p * 2) / 6.25
        table.insert(ups, vector.normalize(UP + flat(bend) * (9 * w.bank) + side * (math.cos(ph) * a * 0.12)))
    end
    w.e:body(pts, ups)
    for m, l in w.legs do
        local p = time.now * 2.1 * w.beat + m * 1.7
        w.e:turn(l .. "_0", 0, math.sin(p) * 11, math.sin(p * 0.6) * 5)
        w.e:turn(l .. "_1", 0, math.sin(p - 0.8) * 13, 0)
        w.e:turn(l .. "_2", 0, math.sin(p - 1.5) * 15, 0)
    end
    if w.jaw then w.e:turn(w.jaw, 0, -4 + 5 * math.sin(time.now * 0.9) * math.sin(time.now * 0.37), 0) end
end

function M.update(dt)
    for k = #M.list, 1, -1 do
        if not M.list[k].e.alive then table.remove(M.list, k) end
    end
    for _, w in M.list do
        if w.t then w.t += dt end
        M.place(w)
    end
end

return M
