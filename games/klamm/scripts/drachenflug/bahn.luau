-- Drachenflug, Bahn und Haltung: wohin der Kopf fliegt und wie der Leib liegt, wenn er nicht fliegt.
local linien = require("drachenflug/linien")
local mag, norm = vector.magnitude, vector.normalize
local floor = math.floor
local ZERO = v3(0, 0, 0)
local D = {}

local function ort(w) return if type(w) == "table" then w[1] or w.ort else w end

function D:fliege(w, o)
    o = o or {}
    local L = self.art.laenge
    local alt, b = self.bahn, { P = {}, T = {}, K = {}, H = {}, V = {}, rufe = {} }
    local c, start = {}, 1
    if o.neu or not self.p then
        -- Auftauchen: der Leib liegt gerade hinter dem ersten Punkt
        local a, z = ort(w[1]), ort(w[2])
        local r = norm(a - z)
        for i = math.ceil(L) + 8, 1, -1 do
            b.P[#b.P + 1] = a + r * i
        end
        for _, x in w do
            c[#c + 1] = ort(x)
        end
        self.s, self.p = #b.P, nil
    elseif self.modus == "bahn" then
        local i1 = floor(self.s) + 2
        for i = math.max(1, i1 - math.ceil(L) - 8), i1 do
            b.P[#b.P + 1] = alt.P[math.min(i, #alt.P)]
        end
        self.s -= math.max(1, i1 - math.ceil(L) - 8) - 1
        c[1] = b.P[#b.P]
    else
        -- Aus einer Haltung heraus: der Leib selbst ist die Bahn
        local r = {}
        for i = #self.p, 1, -1 do
            r[#r + 1] = self.p[i]
        end
        local a = r[1] * 2 - r[2]
        table.insert(r, 1, a + (a - r[1]) * 6)
        b.P = linien.zug(r, 1)
        self.s = #b.P
        c[1] = b.P[#b.P]
        for j = 1, #self.p do
            self.m[j] = ZERO
            self.mv[j] = self.pv[j] * 0.6
        end
    end
    if not o.neu then
        for _, x in w do
            c[#c + 1] = ort(x)
        end
        start = #b.P
        -- Erst ein Stück in der alten Richtung weiter, dann einlenken
        local r = norm(b.P[#b.P] - b.P[#b.P - 3])
        local l = mag(c[2] - c[1])
        if l > 24 then table.insert(c, 2, c[1] + r * math.min(l * 0.28, 16)) end
    end
    local vorne = #b.P
    for i, p in linien.zug(c, 1) do
        if i > 1 or o.neu then b.P[#b.P + 1] = p end
    end
    -- Ecken der Krümmung glätten
    local P, n = b.P, #b.P
    for _ = 1, 3 do
        local g = {}
        for i = math.max(start - 3, 4), n - 3 do
            g[i] = (P[i - 3] + P[i - 2] + P[i - 1] + P[i] + P[i + 1] + P[i + 2] + P[i + 3]) / 7
        end
        for i, p in g do
            P[i] = p
        end
    end
    linien.vermessen(b)
    -- Wunschtempo und Rufe an die Meter der Bahn hängen
    local k, letzt = math.max(vorne, 1), self.v0
    for _, x in w do
        if type(x) ~= "table" then continue end
        local z, best, bi = ort(x), 1e9, k
        for i = k, n do
            local l = mag(P[i] - z)
            if l < best then
                best = l
                bi = i
            elseif l > best + 60 then
                break
            end
        end
        if x[2] then table.insert(b.V, { bi, x[2] }) end
        if x.ruf then table.insert(b.rufe, { bi, x.ruf }) end
        k = bi
    end
    if o.v then
        self.v0 = o.v
        if o.neu then self.v = o.v end
    end
    if o.neu and b.V[1] and not o.v then self.v = b.V[1][2] end
    self.bahn, self.modus, self.t, self.gemeldet = b, "bahn", 0, false
    if not self.p then
        self.p, self.hoehen = {}, table.create(self.art.punkte, UP)
        for j = 1, self.art.punkte do
            self.p[j] = b.P[math.max(1, floor(self.s - (j - 1) / (self.art.punkte - 1) * L))]
            self.pv[j] = b.T[math.max(1, self.s)] * self.v
        end
    end
    return self
end

-- Wie weit ist es auf der Bahn noch bis zum Ende, in Metern
function D:rest() return if self.modus == "bahn" then #self.bahn.P - self.s else 0 end

-- In eine Haltung gehen: ziel(d, t) gibt die Punkte vom Kopf zum Schwanz, o.weich = wie rasch
function D:halte(ziel, o)
    o = o or {}
    self.ziel, self.modus, self.t, self.weich = ziel, "halt", 0, o.weich or 2.2
    local g = ziel(self, 0)
    if self.p then
        for j, p in self.p do
            self.m[j] = p - g[j] - self.o[j]
            self.mv[j] = self.pv[j]
        end
    end
    return self
end

return D
