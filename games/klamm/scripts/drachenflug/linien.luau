-- Drachenflug, Linien: weiche Züge durch Punkte, ihre Vermessung und das Ablesen von Werten unterwegs.
local mag, norm = vector.magnitude, vector.normalize
local floor = math.floor
local ZERO = v3(0, 0, 0)
local L = {}

-- Weicher Zug durch Punkte, alle `ds` Meter ein Ort
function L.zug(c, ds)
    local n, roh = #c, {}
    local at = function(i)
        if i < 1 then
            return c[1] * 2 - c[2]
        elseif i > n then
            return c[n] * 2 - c[n - 1]
        end
        return c[i]
    end
    for i = 1, n - 1 do
        local a, b, e, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        -- Tangenten nach Abständen gewichtet, sonst überschießt die Kurve bei ungleichen Wegpunkten
        local l0, l1, l2 = math.max(mag(b - a), 0.1), math.max(mag(e - b), 0.1), math.max(mag(d - e), 0.1)
        local m0 = ((b - a) / l0 * l1 + (e - b) / l1 * l0) / (l0 + l1) * l1
        local m1 = ((e - b) / l1 * l2 + (d - e) / l2 * l1) / (l1 + l2) * l1
        local k = math.max(4, math.ceil(l1 / (ds * 0.5)))
        for j = 0, if i == n - 1 then k else k - 1 do
            local t = j / k
            local t2, t3 = t * t, t * t * t
            roh[#roh + 1] = b * (2 * t3 - 3 * t2 + 1) + m0 * (t3 - 2 * t2 + t) + e * (3 * t2 - 2 * t3) + m1 * (t3 - t2)
        end
    end
    local aus, rest = { roh[1] }, ds
    for i = 2, #roh do
        local a, b = roh[i - 1], roh[i]
        local l = mag(b - a)
        local s = rest
        while s <= l do
            aus[#aus + 1] = a + (b - a) * (s / l)
            s += ds
        end
        rest = s - l
    end
    return aus
end

-- Haltung aus wenigen Stützpunkten: `n` Orte im gleichen Abstand, zusammen `laenge` lang
function L.haltung(c, laenge, n)
    local st = laenge / (n - 1)
    local a = L.zug(c, st)
    while #a < n do
        local m = #a
        a[m + 1] = a[m] + (a[m] - a[m - 1])
    end
    for i = #a, n + 1, -1 do
        a[i] = nil
    end
    return a
end

-- Richtung, Krümmung und waagerechter Kurs je Meter
function L.vermessen(b)
    local P, n = b.P, #b.P
    for i = 1, n do
        local p, q, r = P[i], P[math.min(i + 2, n)], P[math.max(i - 2, 1)]
        local t = norm(q - r + v3(0, 0, 1e-5))
        b.T[i] = t
        b.K[i] = if i > 2 and i < n - 1 then (q + r - p * 2) / 4 else ZERO
        local f = flat(t)
        b.H[i] = if mag(f) > 0.3 or i == 1 then norm(f + v3(0, 0, 1e-5)) else b.H[i - 1]
    end
end

-- Wert einer Reihe (P, T, K, H) der Bahn b am Meter s, dazwischen weich
function L.wert(b, f, s)
    local n = #b.P
    local i = clamp(floor(s), 1, n - 1)
    return lerp(b[f][i], b[f][i + 1], clamp(s - i, -40, 40))
end

-- Wunschtempo am Meter s
function L.wunsch(d, s)
    local V, a = d.bahn.V, nil
    if #V == 0 then return d.v0 end
    for _, x in V do
        if x[1] >= s then
            if not a then return x[2] end
            return lerp(a[2], x[2], (s - a[1]) / math.max(x[1] - a[1], 1))
        end
        a = x
    end
    return a[2]
end

return L
