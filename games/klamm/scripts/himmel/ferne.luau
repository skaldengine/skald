-- Himmel, Drachen in der Ferne: ziehen Runden um die Gipfel, mal höher, mal tiefer, durch Wolken und hinter Gipfel.
local flug, wurm = require("drachenflug"), require("lindwurm")
local M = require("himmel/stand")
local sin, cos, floor = math.sin, math.cos, math.floor
local tau = math.pi * 2
local F = {}

-- g = { mitte (Höhe der Runde), radius, art = "drache" | "lindwurm", tempo }. Sie ziehen Runden, mal höher, mal tiefer,
-- durch Wolken und hinter Gipfel
function M.fern(g)
    local art = g.art or (if #M.ferne % 2 == 0 then "drache" else "lindwurm")
    local m, R, sinn = g[1] or g.mitte, g[2] or g.radius or 60, if rand() < 0.5 then -1 else 1
    local w = rand(0, tau)
    -- Aus der Ferne genügt ein gröberer Leib
    local A = table.clone(if art == "lindwurm" then wurm.ART else flug.SCHLANGE)
    A.punkte = floor(A.punkte * 0.55)
    A.hals = 3
    local d = flug.neu(
        world:spawn {
            name = art,
            character = art,
            glow = 1,
            pos = m,
            tags = { "himmel" },
            tint = g.farbe,
            scale = g.groesse,
        },
        { v = g.tempo or (if art == "lindwurm" then 22 else 28), still = true, art = A }
    )
    d.fern = true
    local function runde(n)
        local P = {}
        for i = 1, n do
            w += sinn * tau / 5 * rand(0.8, 1.15)
            local r = R * rand(0.75, 1.25)
            P[i] = { m + v3(cos(w) * r, rand(-0.24, 0.3) * R, sin(w) * r), d.v0 * rand(0.85, 1.2) }
        end
        return P
    end
    d.nachschub = function() d:fliege(runde(5)) end
    d:fliege(runde(6), { neu = true, v = d.v0 })
    table.insert(M.ferne, d)
    return d
end

function F.ende()
    for _, d in M.ferne do
        flug.weg(d)
    end
    M.ferne = {}
end

return F
