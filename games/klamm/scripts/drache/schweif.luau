-- Drache, Schweif: fegt über den Boden, hin und nach kurzem Atem zurück.
local kern, W, flug = require("kern"), require("wirkung"), require("drachenflug")
local mag, norm = vector.magnitude, vector.normalize
local beiseite = require("drache/beiseite")
local D = {}

-- Staub und Steine unter dem fegenden Schweif
local function aufwirbeln(d)
    local l = d:leib(0.55, 1)
    for _ = 1, 5 do
        local x = l[math.floor(rand(1, #l + 0.99))]
        local p = v3(x[1].x, 0.1, x[1].z)
        if mag(flat(p)) < 21 then
            W.staub(p, 2, 0.45, 2.4)
            if rand() < 0.4 then W.steine(p, 2, 4) end
        end
    end
end

-- Der Schweif fegt über den Boden, hin und nach kurzem Atem zurück. Dünn an der Spitze (springen), dick am Ansatz
-- (rollen)
function D:schweif(b, act)
    local d = self.d
    if not d then return 0 end
    if self.lauf then stop(self.lauf) end
    local h, m = b.h.e, kern.mitte
    local w = yaw_to(m, h.pos) + 180 + rand(-25, 25)
    local seite = if rand() < 0.5 then 1 else -1
    local r = dir_of(w)
    local fuss = m + r * 20.5
    local zwei = rand() < 0.6
    local T = { 2.5, 1.15, 0.95, 1.05 }
    local dauer = T[1] + T[2] + (if zwei then T[3] + T[4] else 0)
    local arm, hoch, schnell = -62 * seite, 6, 0
    d.nachschub = nil
    d:halte(function(_, t)
        local a = dir_of(w + 180 + arm)
        local z = dir_of(w + 180 + arm - clamp(schnell * 0.10, -26, 26))
        local z2 = dir_of(w + 180 + arm - clamp(schnell * 0.2, -46, 46))
        return flug.haltung({
            m + r * 30 + UP * (13 + math.sin(t * 1.3) * 0.5),
            m + r * 34 + UP * 15.5,
            m + r * 31 + UP * 9,
            fuss + r * 3 + UP * (3.2 + hoch * 0.35),
            fuss + a * 5 + UP * (1.0 + hoch * 0.6),
            fuss + (a + z) * 6.5 + UP * (0.62 + hoch),
            fuss + (z + z2) * 10.5 + UP * (0.40 + hoch * 1.15),
            fuss + z2 * 29 + UP * (0.3 + hoch * 1.2),
        }, 41.6, 38)
    end, { weich = 2.6 })
    d.blick = h.pos
    self.lauf = go(function()
        d:bruelle(1.6)
        wait(0.55)
        beiseite(b, w, seite)
        local t = 0.55
        while t < T[1] - 0.45 do
            t += time.dt
            d.blick = h.pos
            wait(0)
        end
        -- Der Schweif holt aus, sinkt, fegt
        W.klang("drache_vorbei", fuss, { range = 120 })
        tween(0.45, function(k)
            hoch = 6 * (1 - k)
            arm = (-62 - 8 * math.sin(k * math.pi)) * seite
        end)
        W.staub(fuss + dir_of(w + 180 + arm) * 14, 30, 0.6, 4)
        local fege = function(von, bis, s)
            local q, hat, alt = 0, false, von
            local vz = if bis > von then 1 else -1
            kern.gefahr(s, function(x, v)
                if dist(x, fuss) < 1 then return false end
                local k = clamp(q + v / s, 0, 1)
                local dw = wrap(yaw_to(fuss, x) - (w + 180 + lerp(von, bis, k * k * (3 - 2 * k)))) * vz
                return dw > -14 and dw < 4 and dist(x, fuss) < 29
            end)
            kern.merke("schweif", "schlag")
            W.klang("glefe_schwung", m, { pitch = 0.5, range = 120 })
            while q < 1 do
                local dt = time.dt
                q = math.min(1, q + dt / s)
                arm = lerp(von, bis, q * q * (3 - 2 * q))
                schnell = (arm - alt) / math.max(dt, 1e-4)
                alt = arm
                aufwirbeln(d)
                W.beben(0.14)
                if not hat then
                    local p, v = d:trifft(h.pos, 1.7, 0.25, 0.5, 1)
                    if p then
                        hat = true
                        kern.treffen(
                            b.h.f,
                            b.f,
                            act,
                            h.pos + UP * 0.9,
                            norm(flat(dir_of(w + 180 + arm + 90 * (if bis > von then 1 else -1))) + v3(0, 0, 0.001))
                        )
                    end
                end
                wait(0)
            end
            schnell = 0
        end
        fege(-62 * seite, 62 * seite, T[2])
        if zwei then
            tween(T[3], function(k) hoch = 2.4 * math.sin(k * math.pi) end)
            hoch = 0
            fege(62 * seite, -62 * seite, T[4])
        end
        tween(0.5, function(k) hoch = 7 * k end)
        self.lauf = nil
        self:kreist()
    end)
    return dauer
end

return D
