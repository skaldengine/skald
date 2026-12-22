-- Himmel, Kampf: zwei Drachen kämpfen in der Ferne und lösen sich.
local drachen = require("himmel/drachen")
local mag, norm = vector.magnitude, vector.normalize
local sin, cos, floor, atan2 = math.sin, math.cos, math.floor, math.atan2
local tau = math.pi * 2
local schlange, fluegler, abgang, strahl = drachen.schlange, drachen.fluegler, drachen.abgang, drachen.strahl
local JADE, GLUT = drachen.JADE, drachen.GLUT

-- ort, radius = 34, dauer = 16, fort = { v3, v3 } (Richtungen, in
-- die sie abziehen)
return function(o)
    local m, r, T = o.ort, o.radius or 34, o.dauer or 16
    local a, b = schlange { v = 30, name = "kampf_a" }, fluegler { v = 28, name = "kampf_b" }
    a.boen, b.boen = 1.6, 1.6
    local w0 = rand(0, tau)
    local fort = o.fort or { v3(-1, 0.25, -0.6), v3(1, 0.35, -0.3) }
    local A, B = v3(cos(w0), 0, sin(w0)), v3(-cos(w0), 0, -sin(w0))
    -- Aufeinander zu, dann umeinander: gleiche Drehung, halbe Runde versetzt, dabei sinken sie
    -- Jeder Bogen hängt am Winkel: die Bahnen kreuzen sich in der Höhe, erst fallen sie, dann schrauben sie sich hoch
    local function bogen(w, s)
        local R_ = r * (0.78 + 0.26 * sin(w * 1.7 + s))
        return { m + v3(cos(w) * R_, r * 0.55 * sin(w * 0.8 + s * 0.5) + 6 * sin(w * 1.9), sin(w) * R_), 30 }
    end
    local function kreisen(d, w, s, vor)
        local function mehr(n)
            local P = {}
            for i = 1, n do
                w += 0.62
                P[i] = bogen(w, s)
            end
            return P
        end
        local P = mehr(8)
        table.insert(P, 1, vor)
        d:fliege(P, { neu = true, v = vor[2] })
        d.nachschub = function() d:fliege(mehr(6)) end
    end
    kreisen(a, w0, 0, { m + A * r * 5 + UP * 30, 34 })
    kreisen(b, w0 + math.pi, 2.4, { m + B * r * 5 + UP * 22, 29 })
    a.blick = function() return b.p[3] end
    b.blick = function() return a.p[6] end
    local stand = { a, b, fertig = false }
    go(function()
        local t, biss = 0, 0
        while t < T and a.e.alive and b.e.alive do
            local dt = time.dt
            t += dt
            biss -= dt
            -- Im Takt halten: wer vorauseilt, wartet, damit sie sich gegenüber bleiben
            local wa, wb = atan2(a.p[1].z - m.z, a.p[1].x - m.x), atan2(b.p[1].z - m.z, b.p[1].x - m.x)
            local f = (wa - wb) % tau - math.pi
            if mag(flat(a.p[1] - m)) < r * 1.6 then
                a.eile = clamp(1 - f * 0.5, 0.6, 1.5)
                b.eile = clamp(1 + f * 0.5, 0.6, 1.5)
            end
            local l = mag(a.p[1] - b.p[8])
            if biss <= 0 and (l < r * 1.1 or t > 4) then
                biss = rand(2.0, 3.6)
                local w, z = if rand() < 0.5 then a else b, nil
                z = if w == a then b else a
                w:bruelle(0.9)
                local q = z.p[floor(#z.p * 0.25)]
                local p, ri = w:kopf()
                z.o[4] += norm(q - p) * 1.2
                for j = 2, floor(#z.p * 0.6) do
                    z.ov[j] += norm(q - p) * rand(6, 12)
                end
                z.rv[6] += rand(-3, 3)
                for _ = 1, 16 do
                    strahl(p, ri, 6, if w == a then JADE else GLUT, 1.6, 30)
                    p, ri = w:kopf()
                    wait(0.04)
                end
            end
            wait(0)
        end
        for i, d in { a, b } do
            d.blick = nil
            d.eile = 1
            local f = norm(fort[i])
            d:fliege { { d.p[1] + f * 60, 40 }, { d.p[1] + f * 190 + UP * 10, 40 }, d.p[1] + f * 420 + UP * 40 }
            abgang(d, o)
        end
        stand.fertig = true
    end)
    return stand
end
