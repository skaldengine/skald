-- Himmel, Reiher: ziehen einen Weg entlang, zwei Flügel mit eigenem, langsamem Schlag.
local M = require("himmel/stand")
local mag, norm, cross = vector.magnitude, vector.normalize, vector.cross
local sin, cos, floor, atan2 = math.sin, math.cos, math.floor, math.atan2
local grad, tau = 180 / math.pi, math.pi * 2
local R = {}

-- n Reiher ziehen durch die Punkte
function M.reiherzug(punkte, n, o)
    o = o or {}
    local z = { w = punkte, s = 0, b = {}, l = {} }
    local L = 0
    for i = 2, #punkte do
        z.l[i] = L
        L += mag(punkte[i] - punkte[i - 1])
        z.l[i] = L
    end
    z.l[1] = 0
    z.L = L
    for i = 1, n or 3 do
        local f = { 0.42, 0.45, 0.48, 1 }
        local e = world:spawn {
            model = "reiher",
            pos = punkte[1],
            rt = false,
            wind = false,
            tint = f,
            scale = o.groesse or 1.15,
        }
        local l, r =
            world:spawn {
                model = "reiher_l",
                rt = false,
                wind = false,
                tint = { 0.20, 0.22, 0.25, 1 },
                scale = o.groesse or 1.15,
            }, world:spawn {
                model = "reiher_r",
                rt = false,
                wind = false,
                tint = { 0.20, 0.22, 0.25, 1 },
                scale = o.groesse or 1.15,
            }
        z.b[i] = {
            e = { e, l, r },
            zur = (i - 1) * 3.4 + rand(0, 1),
            quer = (if i % 2 == 0 then 1 else -1) * floor(i / 2) * 2.2 + rand(-0.4, 0.4),
            ph = rand(0, tau),
            g = rand(0, 5),
            hoch = rand(-0.5, 0.5),
        }
    end
    table.insert(M.reiher, z)
    return z
end

local function auf(z, s)
    local i = 2
    while i < #z.w and s > z.l[i] do
        i += 1
    end
    local n = #z.w
    local a, b = z.w[i - 1], z.w[i]
    local u = clamp((s - z.l[i - 1]) / math.max(z.l[i] - z.l[i - 1], 0.1), 0, 1)
    local c, d = z.w[math.max(i - 2, 1)], z.w[math.min(i + 1, n)]
    local u2, u3 = u * u, u * u * u
    return a * (2 * u3 - 3 * u2 + 1)
        + (b - c) * 0.5 * (u3 - 2 * u2 + u)
        + b * (3 * u2 - 2 * u3)
        + (d - a) * 0.5 * (u3 - u2)
end

local function reiher_tick(z, dt)
    z.s += 8.6 * dt
    for _, b in z.b do
        local s = math.max(z.s - b.zur, 0)
        local p, q = auf(z, s), auf(z, s + 1.5)
        local r = norm(q - p + v3(0, 0, 1e-4))
        local seit = cross(r, UP)
        b.g -= dt
        if b.g < -1.6 then b.g = rand(3, 7) end
        b.kr = damp(b.kr or 1, if b.g > 0 then 1 else 0.06, 3, dt)
        b.ph += dt * tau * 1.55
        local f = sin(b.ph) + 0.18 * sin(2 * b.ph)
        p += seit * b.quer + UP * (b.hoch - f * 0.09 * b.kr)
        local y, n = atan2(-r.x, -r.z) * grad, math.asin(clamp(r.y, -1, 1)) * grad
        local w = 7 + f * 34 * b.kr
        for i, e in b.e do
            e.pos = p
            e.visible = z.s > b.zur and s < z.L - 1
            e:rotate(y, n + (if i > 1 then cos(b.ph) * -9 * b.kr else 0), if i == 1 then 0 elseif i == 2 then -w else w)
        end
    end
    return z.s < z.L + 14
end

local function weg(z)
    for _, b in z.b do
        for _, e in b.e do
            if e.alive then e:remove() end
        end
    end
end

function R.tick(dt)
    for i = #M.reiher, 1, -1 do
        local z = M.reiher[i]
        if not reiher_tick(z, dt) then
            weg(z)
            table.remove(M.reiher, i)
        end
    end
end

-- Alle halbe Minute bricht ein neuer Zug auf einem der Wege auf
function R.zuege(dt)
    if not M.zuege or #M.zuege == 0 then return end
    M.zug_t -= dt
    if M.zug_t <= 0 then
        M.zug_t = rand(28, 50)
        M.reiherzug(M.zuege[floor(rand(1, #M.zuege + 0.999))], floor(rand(2, 4.9)))
    end
end

function R.ende()
    for _, z in M.reiher do
        weg(z)
    end
    M.reiher = {}
end

return R
