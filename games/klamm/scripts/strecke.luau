-- Der begehbare Streifen: eine Mittellinie mit freiem Platz links und rechts, gemessen von den Generatoren in art/.
--   local s = strecke.neu("werte/weg", e, { von = 3, rand = 0.32 }); s:halte()  jeden Tick nach dem Lenken
--   s.i = Station (mit Bruchteil), s.s = Meter ab dem Anfang, s:ort(meter, seite) = Punkt, s:richtung(meter)
local M = {}
local S = {}
S.__index = S
local norm, mag, dot = vector.normalize, vector.magnitude, vector.dot

function M.neu(datei, e, o)
    o = o or {}
    local W = data(datei).weg
    local P, L = {}, { 0 }
    for i, w in W do
        P[i] = v3(w[1], 0, w[2])
        if i > 1 then L[i] = L[i - 1] + mag(P[i] - P[i - 1]) end
    end
    local s = setmetatable({
        W = W,
        P = P,
        L = L,
        e = e,
        rand = o.rand or 0.32,
        von = o.von or 0,
        bis = o.bis or L[#L],
        k = 1,
        s = 0,
        seite = 0,
    }, S)
    s:suche(true)
    return s
end

local function feld(self, m)
    -- Abschnitt zu einer Länge, die Stationen stehen fast gleich weit auseinander
    local L, n = self.L, #self.L
    local k = clamp(math.floor(m / L[n] * (n - 1)) + 1, 1, n - 1)
    while k < n - 1 and L[k + 1] < m do
        k += 1
    end
    while k > 1 and L[k] > m do
        k -= 1
    end
    return k, clamp((m - L[k]) / (L[k + 1] - L[k]), 0, 1)
end

function S:richtung(m)
    local k = feld(self, m)
    return norm(self.P[k + 1] - self.P[k])
end

function S:ort(m, seite)
    local k, t = feld(self, m)
    local p = lerp(self.P[k], self.P[k + 1], t)
    local r = self:richtung(m)
    p += v3(-r.z, 0, r.x) * (seite or 0)
    return v3(p.x, world:ground(p.x, p.z), p.z)
end

function S:platz(m)
    local k, t = feld(self, m)
    local a, b = self.W[k], self.W[k + 1]
    return lerp(a[3], b[3], t), lerp(a[4], b[4], t)
end

-- Wo auf der Linie steht er? Sucht in der Nähe des letzten Orts, mit `alles` überall
function S:suche(alles)
    local p, best = flat(self.e.pos), 1e9
    local erster = if alles then 1 else math.max(1, self.k - 8)
    local letzter = if alles then #self.P - 1 else math.min(#self.P - 1, self.k + 8)
    for k = erster, letzter do
        local a, b = self.P[k], self.P[k + 1]
        local d = b - a
        local l = mag(d)
        local t = clamp(dot(p - a, d) / (l * l), 0, 1)
        local q = a + d * t
        local w = mag(p - q)
        if w < best then
            best = w
            self.k = k
            self.s = self.L[k] + l * t
            self.seite = dot(p - q, v3(-d.z, 0, d.x) / l)
        end
    end
end

-- Seitlich weich am Rand festhalten, vorn und hinten an den Enden
function S:halte()
    self:suche()
    local e = self.e
    local l, r = self:platz(self.s)
    local q = clamp(self.seite, -math.max(l - self.rand, 0.02), math.max(r - self.rand, 0.02))
    local m = clamp(self.s, self.von, self.bis)
    if math.abs(q - self.seite) > 0.001 or math.abs(m - self.s) > 0.001 then
        local z = self:ort(m, q)
        e.pos = v3(z.x, e.pos.y, z.z)
        self.s, self.seite = m, q
    end
end

-- Einen beliebigen Punkt, etwa die Kamera, seitlich zwischen den Wänden halten
function S:innen(p, rand)
    local q, best, k0, t0 = flat(p), 1e9, 1, 0
    for k = math.max(1, self.k - 24), math.min(#self.P - 1, self.k + 6) do
        local a, b = self.P[k], self.P[k + 1]
        local d = b - a
        local t = clamp(dot(q - a, d) / dot(d, d), 0, 1)
        local w = mag(q - a - d * t)
        if w < best then
            best, k0, t0 = w, k, t
        end
    end
    local a, b = self.P[k0], self.P[k0 + 1]
    local d = norm(b - a)
    local n = v3(-d.z, 0, d.x)
    local c = lerp(a, b, t0)
    local seite = dot(q - c, n)
    local l, r = lerp(self.W[k0][3], self.W[k0 + 1][3], t0), lerp(self.W[k0][4], self.W[k0 + 1][4], t0)
    local z = clamp(seite, -math.max(l - rand, 0), math.max(r - rand, 0))
    return if math.abs(z - seite) < 0.001 then p else p + n * (z - seite)
end

return M
