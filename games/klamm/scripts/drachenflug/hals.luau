-- Drachenflug, Hals und Maul: der Kopf schaut voraus, bevor der Leib folgt, das Maul atmet und brüllt.
local rau = require("drachenflug/rauschen")
local wert = require("drachenflug/linien").wert
local norm, cross, dot = vector.normalize, vector.cross, vector.dot
local sin, atan2 = math.sin, math.atan2
local D = {}

-- Wohin er schaut: d.blick ist ein Ort, ein Wesen, eine Funktion oder nil (dann auf die Bahn voraus)
local function ziel(d, b, von)
    local blick = d.blick
    if type(blick) == "function" then
        blick = blick(d)
    elseif blick and type(blick) ~= "vector" then
        blick = if blick.alive then blick.pos + UP * 1.4 else nil
    end
    if blick then return norm(blick - von), 1.05 end
    if d.modus == "halt" then return nil end
    return norm(wert(b, "P", math.min(d.s + 9 + d.v * 0.35, #b.P + 20)) - von), 0.6
end

function D:schaue(dt, b, pts, ups)
    local A = self.art
    local tan = norm(pts[1] - pts[3])
    local seit = norm(cross(tan, ups[1]))
    local oben = cross(seit, tan)
    local rohr, grenze = ziel(self, b, pts[1])
    if rohr then
        local vorn = dot(rohr, tan)
        local gier, nick = atan2(dot(rohr, seit), math.max(vorn, -0.2)), math.asin(clamp(dot(rohr, oben), -1, 1))
        if vorn < -0.35 then
            gier *= 0.3
            nick *= 0.3
        end
        self.kg = damp(self.kg, clamp(gier, -grenze, grenze), 3.2, dt)
        self.kn = damp(self.kn, clamp(nick, -0.8, 0.8), 3.2, dt)
    else
        self.kg = damp(self.kg, 0, 2, dt)
        self.kn = damp(self.kn, 0, 2, dt)
    end
    local hals = A.hals or 5
    for j = 1, hals do
        local k = (1 - (j - 1) / hals) ^ 2 * A.laenge / (A.punkte - 1) * hals * 0.34
        pts[j] += (seit * self.kg + oben * self.kn) * k
    end
end

-- Kopf und Kiefer drehen: Blick, Nicken, Atem, Brüllen
function D:maulen(dt)
    local A, e, zeit = self.art, self.e, self.uhr
    local rest = 0.55
    local grad = 180 / math.pi
    self.nicken = damp(self.nicken, self.nick_ziel, 5, dt)
    e:turn(
        A.kopf,
        -self.kg * rest * grad + rau(self, zeit * 0.7, 9) * 2.5,
        self.kn * rest * grad + self.nicken + rau(self, zeit * 0.9, 12) * 1.8 - self.maul_ist * 6,
        -self.kg * 10
    )
    local mz = math.max(self.maul, 0.05 + 0.05 * sin(zeit * 1.1))
    self.maul_ist = damp(self.maul_ist, mz, if mz > self.maul_ist then 9 else 4, dt)
    e:turn(
        A.kiefer,
        rau(self, zeit * 9, 3) * 2.2 * self.maul_ist,
        -A.maul * self.maul_ist + rau(self, zeit * 13, 5) * 2.0 * self.maul_ist,
        0
    )
end

return D
