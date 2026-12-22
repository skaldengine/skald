-- Lindwurm, Flügel: Arm, Hand, Finger und Flughaut in jedem Augenblick des Schlags.
local flug = require("drachenflug")
local rau = require("drachenflug/rauschen")
local knochen = require("lindwurm/knochen")
local takt = require("lindwurm/takt")
local sin, pi = math.sin, math.pi
local SEITEN, NAMEN = knochen.SEITEN, knochen.NAMEN
local AB, lage, huegel = takt.AB, takt.lage, takt.huegel
local wind = require("lindwurm/wind")

-- Richtung jeder Bahn der Flughaut vom Handgelenk nach außen (x, z), rechte Seite. Die vierte hängt am Unterarm.
local TUCH = { { 0.80, 0.60 }, { 0.52, 0.85 }, { 0.10, 0.99 }, { -0.06, 1.0 } }
local FINGER = { { 1.0, 0.05 }, { 0.80, 0.60 }, { 0.33, 0.94 }, { -0.12, 0.99 } }
-- Wie weit sich jeder Finger beim Falten an den Unterarm legt
local ZU = { 100, 66, 34, 6 }

-- Finger und Flughaut der Seite i. f = wie weit gefaltet, hebt = im Aufschlag, last = Druck auf der Haut
local function finger(d, i, f, hebt, last)
    local e, s, n = d.e, SEITEN[i][2], NAMEN[i]
    local zu, auf = d.zu, d.auf * (1 - d.zu)
    local offen, tempo = 1 - zu, clamp(d.v / 40, 0, 1.4)
    for k = 1, 4 do
        local r, q = FINGER[k], n.f[k]
        local y = -ZU[k] * f * (0.55 + 0.45 * zu) * (if k == 1 then 0.9 else 1)
            + (if k == 1 then 5 * auf else -4 * auf * (k - 2.5))
        local flatter = rau(d, d.uhr * (9 + k) + k * 2, k) * (1.2 + 3.2 * hebt + 1.4 * tempo * (1 - f))
        local b1 = last * 8 - hebt * 12 + flatter * 0.35 - 3
        local b2 = last * 13 - hebt * 15 + flatter - 4
        b1 *= offen
        b2 *= offen
        e:turn(q[1], s * y, -r[2] * b1 * 0.5, s * r[1] * b1 * 0.5)
        e:turn(q[2], s * -9 * f, -r[2] * b1, s * r[1] * b1)
        if d.fern then continue end
        e:turn(q[3], s * -9 * f, -r[2] * b2, s * r[1] * b2)
        -- Haut zwischen den Fingern: Bauch unter Last, beim Heben schlägt sie um und knattert
        local g = TUCH[k]
        local kn = rau(d, d.uhr * (13 + 2 * k), k * 4 + i) * (2 + 9 * hebt + 4 * tempo) * offen
        local bau = (last * 13 - hebt * 16 + kn * 0.5) * (1 - 0.6 * f) - 8 * zu
        e:turn(n.t[k][1], s * y * 0.55, -g[2] * bau, s * g[1] * bau)
        local ge = -bau * 1.75 + kn
        e:turn(n.t[k][2], 0, -g[2] * ge, s * g[1] * ge)
    end
end

local function fluegel(d, dt)
    local e, w = d.e, d.will
    d.zu = damp(d.zu, d.falten, if d.falten > d.zu then 2.2 else 4.5, dt)
    d.sturz = damp(d.sturz, d.stuerzen, 2.6, dt)
    local zu, st, auf = d.zu, d.sturz, d.auf * (1 - d.zu)
    local offen = 1 - zu
    local tempo = clamp(d.v / 40, 0, 1.4)
    -- Rollen: der hohe Flügel arbeitet, der tiefe gibt nach
    local quer = clamp(d.rv[8] * 0.35, -0.5, 0.5)
    local zeit = d.uhr
    for i, sx in SEITEN do
        local s, n = sx[2], NAMEN[i]
        local t = d.takt - (if s < 0 then 0.012 else 0)
        local L, L2, L3 = lage(t), lage(t - 0.07), lage(t - 0.13)
        -- Schlagwinkel: oben 46°, unten -30°, gleitend leicht hochgestellt
        local gleit = 7
            + 2.2 * rau(d, zeit * 0.9, i * 5)
            + (1 - w) * (6.5 * rau(d, zeit * 0.55, 3) + s * 5 * rau(d, zeit * 1.3, 11))
            - quer * s * 26
            - 5 * tempo * (1 - w)
        local amp = (34 + 10 * w) * w * offen
        local hebt = huegel(t, AB - 0.05, 1.03) * w * offen
        local last = (huegel(t, -0.02, AB + 0.02) * 1.25 - hebt * 0.55) * w
            + (1 - w) * (0.42 + 0.15 * rau(d, zeit * 1.7, i))
        local a = gleit * offen + 6 * w + L * amp + auf * 10
        local fegen = (L * 7 * w + 5 * hebt + (1 - w) * 7 * rau(d, zeit * 0.5, 6)) * offen - auf * 14 + st * 34
        local kipp = (-13 * sin(pi * clamp((t % 1) / AB, 0, 1)) * (if (t % 1) < AB then 1 else 0) + 24 * hebt) * w
            + auf * 16
            + (3 + 4 * (1 - w)) * rau(d, zeit * 1.1, i * 3)
        -- Falten: Oberarm zurück, Unterarm vor, Hand zurück. Beim Aufschlag nur halb
        local f = math.max(zu, hebt * 0.50, st * 0.58)
        e:turn(n.fl_0, -s * (fegen + 34 * f + 8 * zu), kipp * (1 - f * 0.6) - 8 * zu, s * (a + 30 * zu - 6 * st))
        e:turn(n.fl_1, s * 74 * f, 4 * hebt, s * ((-6 - 8 * w) * hebt - 26 * zu + (L2 - L) * 9 * w + last * 3))
        -- Das Handgelenk hängt nach: hoch unter Last, schlaff nach unten beim Heben
        local hand = (last * 7 - hebt * 34 + (L3 - L) * 12 * w) * offen - 6 * zu - 5 * st
        e:turn(n.fl_2, -s * (88 * f), kipp * 0.25 * offen + 5 * hebt, s * hand)
        e:turn(n.daumen, s * (12 + 14 * zu), 10 * f + 6 * sin(zeit + i), 0)
        finger(d, i, f, hebt, last)
        e:turn(n.vorn, 0, 10 * last - 6 * hebt, 0)
        if d.druck > 0.05 and flug.wirkung > 0 and not d.still then
            wind.druck(d, e:bone(n.fl_2))
            if i == 2 then d.druck = 0 end
        end
    end
    wind.fahnen(d, dt)
end

return fluegel
