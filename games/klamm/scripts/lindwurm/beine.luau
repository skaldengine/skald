-- Lindwurm, Beine: im Flug nach hinten gestreckt, zum Greifen nach vorn, stehend mit den Füßen auf dem Fels.
local rau = require("drachenflug/rauschen")
local knochen = require("lindwurm/knochen")
local mag, norm, dot = vector.magnitude, vector.normalize, vector.dot
local sin, floor, tau = math.sin, math.floor, math.pi * 2
local grad = 180 / math.pi
local SEITEN, NAMEN = knochen.SEITEN, knochen.NAMEN

-- Beine: im Flug nach hinten gestreckt, zum Greifen nach vorn, stehend mit den Füßen auf dem Fels
local function beine(d, dt)
    local e = d.e
    local greif = math.max(d.greifen or 0, if d.modus == "bahn" then smooth((d.auf - 0.25) * 1.6) * 0.45 else 0)
    d.gr = damp(d.gr, greif, 3.2, dt)
    d.steht = damp(d.steht, if d.fuss then 1 else 0, if d.fuss then 7 else 5, dt)
    local g, st = d.gr, d.steht
    d.stand = d.fuss or d.stand
    for i, sx in SEITEN do
        local s, n = sx[2], NAMEN[i]
        local z = rau(d, d.uhr * 1.9, i * 4) * 3 * (1 - st)
        local wip = sin((d.takt - 0.2) * tau) * 5 * d.will * (1 - st)
        local h, k, f = lerp(-88, 34, g) + z + wip, lerp(24, -4, g) + z, lerp(-32, 26, g) + z * 2
        if st > 0.01 and d.p and d.stand then
            -- Zwei Glieder auf den Fuß ausrichten: Hüfte und Knie in der Ebene des Leibs, der Mittelfuß bleibt steil
            local L = d.art.laenge / (d.art.punkte - 1)
            local q = 7.55 / L + 1
            local j = floor(q)
            local pa = lerp(d.p[j], d.p[j + 1], q - j)
            local r = norm(d.p[j - 1] - d.p[j + 2])
            local o = norm(d.hoehen[j] - r * dot(d.hoehen[j], r))
            local ziel = d.stand[i] + v3(0, 0.62, 0) - d.richt * 0.30
            local w = ziel - (pa - o * 0.18)
            local vx, vy = dot(w, r), dot(w, o)
            local l1, l2 = 1.40, 1.48
            local l = clamp(mag(v3(vx, vy, 0)), 0.5, l1 + l2 - 0.02)
            -- Winkel gegen "gerade nach unten", vorwärts positiv
            local zum = math.atan2(vx, -vy)
            local c1 = math.acos(clamp((l1 * l1 + l * l - l2 * l2) / (2 * l1 * l), -1, 1))
            local a1 = zum + c1
            local knie = v3(math.sin(a1) * l1, -math.cos(a1) * l1, 0)
            local a2 = math.atan2(vx - knie.x, -(vy - knie.y))
            -- Ruhelage: Oberschenkel 40° nach vorn, Unterschenkel 62° nach hinten, Mittelfuß 40° nach vorn
            local neig = math.atan2(r.y, mag(flat(r))) * grad
            local H = a1 * grad - 40
            local K = (a2 - a1) * grad + 40 + 62
            local F = (8 - neig) - 40 - (H + K)
            h, k, f = lerp(h, H, st), lerp(k, K, st), lerp(f, F, st)
            d.zehen = -(h + k + f) - neig
        end
        e:turn(n.bein_0, s * (-5 + 6 * g) * (1 - st), h, s * (8 - 14 * g) * (1 - st))
        e:turn(n.bein_1, 0, k, 0)
        e:turn(n.bein_2, 0, f, 0)
        local z0 = lerp(lerp(-38, 30, g), d.zehen or 0, st)
        e:turn(n.zeh_0, 0, z0, 0)
        e:turn(n.zeh_1, 0, lerp(lerp(30, -34, g), d.zehen or 0, st), 0)
    end
end

return beine
