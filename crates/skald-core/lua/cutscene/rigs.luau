-- Kamerafahrten vom Set: jede gibt eine Funktion zurück, die für 0 bis 1 Ort, Blickziel und Bildwinkel nennt.
-- Alle Maße gelten um `at` (Ding, "name:knochen" oder Stelle), Winkel als Kompass um diesen Punkt.
local R = {}

local function around(at, yaw, dist, height) return at + dir_of(yaw) * dist + UP * height end
local function two(r, name, or_else)
    local v = r[name]
    if v == nil then return or_else, or_else end
    if type(v) == "table" then return v[1], v[2] end
    return v, v
end
-- Glatte Kurve durch Punkte in gleichmäßigem Tempo (Catmull-Rom, nach Länge abgetastet). Dazu ihre Länge und wie weit
-- es bis zu jedem der Punkte ist
function R.path(points)
    local p = {}
    for _, v in points do
        table.insert(p, if type(v) == "table" then v3(v[1], v[2], v[3]) else v)
    end
    local n = #p
    local at = function(i, t)
        local a, b, c, d = p[math.max(i - 1, 1)], p[i], p[math.min(i + 1, n)], p[math.min(i + 2, n)]
        return (b * 2 + (c - a) * t + (a * 2 - b * 5 + c * 4 - d) * (t * t) + (b * 3 - a - c * 3 + d) * (t * t * t)) / 2
    end
    local steps, long, last, marks = { { 0, 1, 0 } }, 0, p[1], { 0 }
    for i = 1, n - 1 do
        for k = 1, 16 do
            local q = at(i, k / 16)
            long += vector.magnitude(q - last)
            last = q
            table.insert(steps, { long, i, k / 16 })
        end
        table.insert(marks, long)
    end
    return function(k)
        local want = clamp(k, 0, 1) * long
        local lo, hi = 1, #steps
        while hi - lo > 1 do
            local m = (lo + hi) // 2
            if steps[m][1] <= want then lo = m else hi = m end
        end
        local a, b = steps[lo], steps[hi]
        local f = if b[1] > a[1] then (want - a[1]) / (b[1] - a[1]) else 0
        return at(b[2], (if b[2] == a[2] then a[3] else 0) * (1 - f) + b[3] * f)
    end, long, marks
end

local kinds = {}
-- Schienenfahrt auf das Ziel zu oder von ihm weg: dist = [6, 2]
function kinds.dolly(r, at)
    local d0, d1 = two(r, "dist", 4)
    local h0, h1 = two(r, "height", 0)
    local y0, y1 = two(r, "yaw", 0)
    return function(k) return around(at(), lerp(y0, y1, k), lerp(d0, d1, k), lerp(h0, h1, k)), at() end
end
-- Kran: hoch oder hinab, das Ziel bleibt im Bild
function kinds.crane(r, at)
    local h0, h1 = two(r, "height", 3)
    local d0, d1 = two(r, "dist", 5)
    local y0, y1 = two(r, "yaw", 0)
    return function(k)
        -- Der Ausleger schwenkt auf einem Bogen: am höchsten Punkt steht er näher
        local arc = 1 - 0.14 * math.sin(k * math.pi)
        return around(at(), lerp(y0, y1, k), lerp(d0, d1, k) * arc, lerp(h0, h1, k)), at()
    end
end
kinds.orbit = kinds.dolly
-- Mitfahrt neben etwas, das sich bewegt: offset = [rechts, hoch, zurück] in seinem Blick
function kinds.follow(r, at, thing)
    local o = r.offset or { 1.2, 0.3, 2.2 }
    local from
    local ahead = v3(0, 0, -1)
    return function()
        local p = at()
        if thing and thing.alive then ahead = dir_of(thing.yaw) end
        local want = p + vector.cross(ahead, UP) * o[1] + UP * o[2] - ahead * o[3]
        -- Der Wagen ist träge
        from = if from then from + (want - from) * (1 - math.exp(-3.5 * time.real_dt)) else want
        return from, p
    end
end
-- Fahrt mit Gegenzoom: das Ziel bleibt gleich groß, der Hintergrund zieht
function kinds.vertigo(r, at)
    local d0, d1 = two(r, "dist", 4)
    local y = two(r, "yaw", 0)
    local h = two(r, "height", 0)
    local size = r.size or 1.2
    return function(k)
        local d = lerp(d0, d1, k)
        return around(at(), y, d, h), at(), math.deg(2 * math.atan(size / 2 / d))
    end
end
-- Schiene durch Punkte: points = [[x, y, z], …]
function kinds.rail(r, at)
    local path = R.path(r.points)
    return function(k) return path(k), at() end
end
-- at: Funktion mit dem Ort des Ziels, thing: das Ding selbst, wenn es eins ist
function R.make(r, at, thing)
    local f = kinds[r.kind]
    if not f then error("unknown rig '" .. tostring(r.kind) .. "'", 0) end
    return f(r, at, thing)
end

return R
