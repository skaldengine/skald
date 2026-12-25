-- Drache, Atem: Feuerstrahl vom Rand her, dreht sich langsam über die Arena.
local kern, W, flug = require("kern"), require("wirkung"), require("drachenflug")
local mag, norm = vector.magnitude, vector.normalize
local beiseite = require("drache/beiseite")
local D = {}

-- Glut zieht in den Rachen
local function einsaugen(ort)
    for _ = 1, 3 do
        local x = dir_of(rand(0, 360)) * 3 + UP * rand(-2, 2)
        fx:burst {
            kind = "cinders",
            pos = ort + x,
            count = 1,
            vel = x * -2.2,
            spread = 0.2,
            size = 0.03,
            life = 0.45,
            drag = 0,
            color = { 1.6, 8, 5, 1 },
        }
    end
end

-- Die Linie, auf der es gleich brennt, glimmt vor
local function glimmen(fuss, a)
    for _ = 1, 5 do
        local p = fuss + a * rand(1, 34)
        if mag(flat(p)) < 19 then
            fx:burst {
                kind = "cinders",
                pos = p + UP * 0.05,
                count = 1,
                vel = UP * 0.9,
                spread = 0.2,
                size = 0.018,
                life = 0.7,
                color = { 1.6, 8, 5, 1 },
            }
        end
    end
end

-- Flammen vom Maul bis zum Boden
local function strahl(mund, z)
    local ab = norm(z - mund)
    for _ = 1, 9 do
        fx:burst {
            kind = "flames",
            pos = lerp(mund, z, rand(0, 0.8)),
            count = 1,
            area = v3(0.2, 0.2, 0.2),
            vel = ab * 20,
            spread = 1.1,
            size = 0.55,
            grow = 1.3,
            life = 0.26,
            drag = 0.4,
            color = W.jade,
        }
    end
end

-- Feuer am Boden, `weit` Meter in Richtung a
local function brennen(fuss, a, weit)
    for _ = 1, 26 do
        fx:burst {
            kind = "flames",
            pos = fuss + a * rand(0.5, weit) + UP * 0.15,
            count = 1,
            area = v3(0.35, 0.05, 0.35),
            vel = a * 11 + UP * 2.4,
            spread = 1.1,
            size = 0.7,
            grow = 1.0,
            life = 0.42,
            drag = 1,
            color = W.jade,
        }
    end
end

-- Feuerstrahl vom Rand her, dreht sich langsam über die Arena. Hinter dem Strahl und dicht am Drachen ist es sicher
function D:atem(b, act)
    local d = self.d
    if not d then return 0 end
    if self.lauf then stop(self.lauf) end
    local h, m = b.h.e, kern.mitte
    local w = yaw_to(m, h.pos) + 180 + rand(-30, 30)
    local seite = if rand() < 0.5 then 1 else -1
    local r = dir_of(w)
    local q = dir_of(w + 90)
    local fuss = m + r * 17.5
    local arm = -58 * seite
    local vor, lang = 2.6, 3.3
    d.nachschub = nil
    d:halte(function(_, t)
        local k = m + r * 25 + UP * (6.6 + 0.4 * math.sin(t * 1.7))
        local s = -arm * 0.05
        return flug.haltung({
            k,
            k + r * 5 + UP * 2.6 + q * s,
            k + r * 9 + UP * 6.5 + q * s * 1.6,
            m + r * 33 + UP * 18 + q * 5,
            m + r * 27 + UP * 25 + q * 14,
            m + r * 14 + UP * 27 + q * 21,
            m + UP * 26 + q * 25,
        }, 41.6, 38)
    end, { weich = 2.4 })
    d.blick = fuss + dir_of(w + 180 + arm) * 14
    self.lauf = go(function()
        wait(0.5)
        beiseite(b, w, -seite)
        W.klang("drache_atem", fuss, { range = 120 })
        local t = 0.5
        while t < vor do
            local dt = time.dt
            t += dt
            local a = dir_of(w + 180 + arm)
            d.blick = fuss + a * 14
            local k, kr = d:kopf()
            d.maul = 0.25 + 0.4 * smooth((t - 1.2) / 1)
            einsaugen(k + kr * 2)
            if t > 1.0 then glimmen(fuss, a) end
            wait(0)
        end
        W.klang("jadefeuer_stoss", fuss, { range = 120 })
        W.beben(0.8)
        d.maul = 1
        audio:loop("drachenfeuer", "drache_feuer", 0.9, 0.2, { pos = fuss, range = 90 })
        kern.merke("atem", "schlag")
        t = 0
        local pause, spur = 0, 0
        kern.gefahr(lang, function(x, v)
            local d = flat(x - fuss)
            local k = lerp(-58, 58, smooth((t + v) / lang)) * seite
            return vector.dot(d, dir_of(w + 180 + k)) > 0 and math.abs(vector.dot(d, dir_of(w + 270 + k))) < 1.25
        end)
        while t < lang do
            local dt = time.dt
            t += dt
            pause -= dt
            arm = lerp(-58, 58, smooth(t / lang)) * seite
            local a = dir_of(w + 180 + arm)
            d.blick = fuss + a * 14
            local k, kr = d:kopf()
            strahl(k + kr * 2.2, fuss + a * 1.5)
            local weit = 0
            for x = 1, 34 do
                if mag(flat(fuss + a * x)) < 19 then weit = x end
            end
            weit *= clamp(t / 0.3, 0.1, 1)
            brennen(fuss, a, weit)
            spur -= dt
            if spur < 0 then
                spur = 0.13
                W.licht(fuss + a * rand(3, math.max(weit, 4)) + UP * 0.9, { 0.3, 1, 0.65 }, 120, 0.35, 18)
                W.glut(fuss + a * rand(1, math.max(weit, 2)), 6, 3)
            end
            W.beben(0.10)
            local x = flat(h.pos - fuss)
            local l = vector.dot(x, a)
            local s = vector.dot(x, dir_of(w + 180 + arm + 90))
            if pause <= 0 and l > 0.6 and l < weit and math.abs(s) < 0.85 and b.h.f:hoehe() < 1.6 then
                pause = 0.45
                kern.treffen(b.h.f, b.f, act, h.pos + UP * 0.9, a)
            end
            wait(0)
        end
        audio:loop("drachenfeuer", "drache_feuer", 0, 0.5)
        d.maul = 0
        wait(0.4)
        self.lauf = nil
        self:kreist()
    end)
    return vor + lang
end

return D
