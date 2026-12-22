-- Himmel, Flucht: Vögel brechen aus der Deckung, von Hand gerufen oder weil ein Drache nah vorbeikommt.
local M = require("himmel/stand")
local voegel = require("himmel/voegel")
local mag, norm = vector.magnitude, vector.normalize
local sin, cos, floor = math.sin, math.cos, math.floor
local schreck = M.schreck
local F = {}

-- Aufgescheucht: n Vögel brechen an `ort` aus der Deckung, steigen und ziehen davon
function M.scheuche(ort, richtung, n, o)
    o = o or {}
    M.knall = { ort, 30 }
    M.knall_t = 0.5
    local s = { b = {}, t = 0, r = norm(richtung + UP * 0.55), leben = o.leben or 14 }
    for i = 1, math.max(1, floor((n or 14) * M.dichte)) do
        local b = voegel.neu(
            "vogel",
            ort + v3(rand(-3, 3), rand(0, 1.5), rand(-3, 3)),
            norm(v3(rand(-1, 1), rand(0.6, 1.6), rand(-1, 1))) * rand(5, 9),
            o.farbe or { 0.018, 0.018, 0.022 },
            (o.groesse or 1.1) * rand(0.9, 1.1)
        )
        b.k = rand(0, 20)
        b.warte = rand(0, 0.7)
        s.b[i] = b
        b.e[b.i].visible = false
    end
    table.insert(M.fliehende, s)
    audio:play("vogelschwarm", { pos = ort, vol = clamp((n or 14) / 40, 0.3, 0.8), pitch = 1.05, range = 100 })
    return s
end

local function flieh_tick(s, dt)
    s.t += dt
    for _, b in s.b do
        if b.warte > 0 then
            b.warte -= dt
            if b.warte <= 0 then b.e[b.i].visible = true end
            continue
        end
        local z = s.r * 15
            + v3(
                sin(s.t * 1.1 + b.k) * 5,
                sin(s.t * 1.7 + b.k * 2) * 2 - math.min(s.t, 6) * 0.8,
                cos(s.t * 0.9 + b.k * 1.4) * 5
            )
        local a = (z - b.v) * 1.1
        b.v += a * dt
        b.p += b.v * dt
        voegel.zeige(b, dt, a, clamp(1.4 - s.t * 0.25, 0, 1))
    end
    return s.t < s.leben
end

function F.tick(dt)
    for i = #M.fliehende, 1, -1 do
        local s = M.fliehende[i]
        if not flieh_tick(s, dt) then
            voegel.alle_weg(s.b)
            table.remove(M.fliehende, i)
        end
    end
end

-- Verstecke: Vögel, die auffliegen, wenn ein Drache oder jemand Schnelles nah vorbeikommt
function F.verstecke(dt)
    for _, s in M.scheu do
        s.ruhe -= dt
        if s.ruhe <= 0 then
            for _, g in schreck do
                if mag(g[1] - s[1]) < g[2] * 1.1 then
                    s.ruhe = 45
                    M.scheuche(s[1], s[2], s[3])
                    break
                end
            end
        end
    end
end

function F.ende()
    for _, s in M.fliehende do
        voegel.alle_weg(s.b)
    end
    M.fliehende, M.scheu = {}, {}
end

return F
