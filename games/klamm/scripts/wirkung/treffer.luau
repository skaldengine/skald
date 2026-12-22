-- Wirkung, Treffer: an Orun, am Helden, an seiner Klinge, dazu die Spur hinter jeder Klinge.
local W = require("wirkung/stand")

function W.treffer(p, r, stark)
    -- Orun ist Rüstung und altes Holz: Funken und Splitter, dazu ein Hauch Jade
    W.funken(p, r, if stark then 46 else 22)
    fx:burst {
        kind = "brocken",
        pos = p,
        count = if stark then 16 else 7,
        vel = r * 3 + UP * 2,
        spread = 3.2,
        size = 0.02,
        life = 0.8,
        gravity = 14,
        color = { 0.32, 0.27, 0.18, 1 },
    }
    fx:burst {
        kind = "glut",
        pos = p,
        count = if stark then 14 else 6,
        vel = r * 2 + UP,
        spread = 2.5,
        size = 0.012,
        life = 0.7,
        color = { 1.4, 6, 3.6, 1 },
    }
    W.licht(p + r * 0.4, { 1, 0.75, 0.45 }, if stark then 70 else 26, 0.13, 8)
end

function W.verletzt(p, r, stark)
    fx:burst {
        kind = "brocken",
        pos = p,
        count = if stark then 26 else 14,
        vel = r * 3 + UP * 1.5,
        spread = 2.2,
        size = 0.014,
        life = 0.7,
        gravity = 13,
        color = { 0.24, 0.012, 0.01, 1 },
    }
    fx:burst {
        kind = "staub",
        pos = p,
        count = 5,
        vel = r * 1.5,
        spread = 0.9,
        size = 0.10,
        grow = 3,
        life = 0.45,
        color = { 0.22, 0.02, 0.015, 0.35 },
    }
    W.rot = math.max(W.rot, if stark then 1 else 0.65)
end

function W.abgewehrt(p, r, perfekt)
    W.funken(p, r, if perfekt then 90 else 34, if perfekt then { 9, 7, 4, 1 } else nil)
    W.licht(
        p,
        if perfekt then { 1, 0.86, 0.6 } else { 1, 0.7, 0.4 },
        if perfekt then 85 else 40,
        if perfekt then 0.22 else 0.12,
        if perfekt then 11 else 8
    )
    if perfekt then
        W.ring(v3(p.x, world:ground(p.x, p.z), p.z), 0.3, 3.4, 0.34, { 3.6, 2.7, 1.5, 0.8 }, 0.35)
        W.kante = 0.7
    end
end

local spuren = {}

function W.spur(e, farbe, leben, ab)
    W.spur_aus(e)
    spuren[e.id] = fx:trail { who = e, color = farbe, life = leben or 0.2, from = ab or 0.35 }
end

function W.spur_aus(e)
    if spuren[e.id] then
        fx:stop(spuren[e.id])
        spuren[e.id] = nil
    end
end

return W
