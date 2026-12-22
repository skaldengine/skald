-- Himmel, Segler: jagen in weiten Schleifen an einer Klippe entlang.
local M = require("himmel/stand")
local voegel = require("himmel/voegel")
local mag = vector.magnitude
local sin, cos, floor = math.sin, math.cos, math.floor
local S = {}

-- n Segler an der Klippe bei ort, o.weite = Faktor auf ihre Schleifen
function M.klippe(ort, n, o)
    o = o or {}
    for i = 1, floor((n or 8) * M.dichte + 0.5) do
        local b = voegel.neu("segler", ort, v3(0, 0, 1), o.farbe or { 0.025, 0.022, 0.02 }, rand(1.25, 1.6))
        b.m = ort
        b.w = v3(rand(0.55, 0.95), rand(0.5, 1.1), rand(0.6, 1.0)) * (if rand() < 0.5 then -1 else 1)
        b.gr = v3(rand(9, 17), rand(3, 8), rand(9, 17)) * (o.weite or 1)
        b.k = rand(0, 40)
        table.insert(M.segler, b)
    end
end

local function segler_tick(b, dt)
    local t = time.now + b.k
    local w, g = b.w, b.gr
    local p = b.m + v3(g.x * sin(t * w.x + b.k), g.y * sin(t * w.y * 1.3 + b.k * 2), g.z * cos(t * w.z + b.k * 0.7))
    local v = (p - b.p) / math.max(dt, 1e-3)
    if mag(v) > 45 then v = b.v end
    local a = (v - b.v) / math.max(dt, 1e-3)
    b.p, b.v = p, v
    voegel.zeige(b, dt, a, if v.y > 3 then 0.6 else 0)
end

function S.tick(dt)
    for _, b in M.segler do
        segler_tick(b, dt)
    end
end

function S.ende()
    voegel.alle_weg(M.segler)
    M.segler = {}
end

return S
