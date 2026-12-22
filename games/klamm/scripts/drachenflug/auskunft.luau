-- Drachenflug, Auskunft: wo Rachen und Leib sind und ob der Leib etwas trifft.
local mag, norm, cross = vector.magnitude, vector.normalize, vector.cross
local D = {}

-- Rachen (dort beginnt der Atem), Richtung des Kopfes, Kiefergelenk
function D:kopf()
    local a = self.e:bone(self.art.kopf)
    local c = self.e:bone(self.art.kiefer)
    local r = self:richtung()
    local s = norm(cross(r, self.hoehen[1]))
    local g = self.art.schlund
    return a + r * g[1] + cross(s, r) * g[2], r, c
end

-- Blickrichtung des Kopfes in der Welt
function D:richtung()
    local p = self.p
    local tan = norm(p[1] - p[3])
    local seit = norm(cross(tan, self.hoehen[1]))
    local oben = cross(seit, tan)
    return norm(tan + seit * self.kg * 0.62 + oben * (self.kn * 0.62 + math.rad(self.nicken)))
end

-- Punkte des Leibs zwischen zwei Anteilen der Länge (0 = Hals, 1 = Schwanzspitze) als { ort, geschwindigkeit, radius }
function D:leib(a, z)
    local t, N = {}, self.art.punkte
    for j = math.max(1, math.floor(a * (N - 1)) + 1), math.min(N, math.ceil(z * (N - 1)) + 1) do
        local x = (j - 1) / (N - 1)
        t[#t + 1] = { self.p[j], self.pv[j], self.art.radius * (1 - 0.8 * smooth((x - 0.55) / 0.45)) }
    end
    return t
end

-- Trifft der Leib zwischen a und z eine stehende Kapsel (Fußpunkt, Höhe, Radius)? Gibt Ort und Geschwindigkeit des
-- Treffers
function D:trifft(ziel, hoehe, radius, a, z)
    local q = self:leib(a or 0, z or 1)
    for i = 1, #q - 1 do
        for k = 0, 2 do
            local u = k / 3
            local p, r = lerp(q[i][1], q[i + 1][1], u), lerp(q[i][3], q[i + 1][3], u)
            local y = clamp(p.y, ziel.y, ziel.y + hoehe)
            if mag(p - v3(ziel.x, y, ziel.z)) < r + radius then return p, lerp(q[i][2], q[i + 1][2], u) end
        end
    end
    return nil
end

return D
